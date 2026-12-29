//! What the user has, and how what two devices know becomes one. Merging gives
//! the same result in any order and any number of times: of two values of a
//! field the newer wins, events only accumulate, and deletion is for good.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::time::{month, Now, DAY};

pub type Id = String;

/// When and where a value was written: a hybrid logical clock
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub struct Stamp {
    pub ms: u64,
    pub n: u32,
    pub device: String,
}

/// A value that can be changed on any device
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Reg<T> {
    pub v: T,
    pub at: Stamp,
}

impl<T: Clone + Ord> Reg<T> {
    fn merge(&mut self, other: &Reg<T>) {
        if (&other.at, &other.v) > (&self.at, &self.v) {
            *self = other.clone();
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub struct Due {
    /// Days since 1970 by the user's calendar
    pub day: i64,
    /// Minutes since midnight, for what happens at a set time
    pub minute: Option<u16>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Step {
    pub text: Reg<String>,
    /// Lower comes first
    pub order: Reg<u64>,
    pub done: Reg<Option<u64>>,
    pub deleted: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Task {
    pub created: u64,
    pub title: Reg<String>,
    pub due: Reg<Option<Due>>,
    /// 1 to 3 dots
    pub energy: Reg<u8>,
    /// The page it was captured from
    pub link: Reg<String>,
    pub done: Reg<Option<u64>>,
    pub deleted: bool,
    pub steps: BTreeMap<Id, Step>,
}

impl Task {
    pub fn open(&self) -> bool {
        !self.deleted && self.done.v.is_none()
    }

    /// The steps that are left to see, in order
    pub fn steps(&self) -> Vec<(&Id, &Step)> {
        let mut steps: Vec<_> = self.steps.iter().filter(|(_, step)| !step.deleted).collect();
        steps.sort_by_key(|(id, step)| (step.order.v, *id));
        steps
    }

    pub fn next_step(&self) -> Option<(&Id, &Step)> {
        self.steps().into_iter().find(|(_, step)| step.done.v.is_none())
    }

    fn scrub(&mut self) {
        if self.deleted {
            *self = Task { created: self.created, deleted: true, ..Task::default() };
        }
        for step in self.steps.values_mut().filter(|step| step.deleted) {
            *step = Step { deleted: true, ..Step::default() };
        }
    }

    fn merge(&mut self, other: &Task) {
        self.deleted |= other.deleted;
        self.created = self.created.max(other.created);
        self.title.merge(&other.title);
        self.due.merge(&other.due);
        self.energy.merge(&other.energy);
        self.link.merge(&other.link);
        self.done.merge(&other.done);
        for (id, theirs) in &other.steps {
            let ours = self.steps.entry(id.clone()).or_default();
            ours.deleted |= theirs.deleted;
            ours.text.merge(&theirs.text);
            ours.order.merge(&theirs.order);
            ours.done.merge(&theirs.done);
        }
        self.scrub();
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Kind {
    Started,
    Done,
    /// *Not now*
    Skipped,
    Snoozed,
    /// A check-in, with energy from 1 to 3
    Energy(u8),
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Event {
    pub at: u64,
    pub kind: Kind,
    #[serde(default)]
    pub task: Id,
    #[serde(default)]
    pub xp: u32,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(default)]
pub struct Settings {
    pub nudges: bool,
    /// Most nudges in a day
    pub cap: u8,
    /// Minutes since midnight
    pub quiet_from: u16,
    pub quiet_to: u16,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { nudges: true, cap: 6, quiet_from: 21 * 60, quiet_to: 8 * 60 }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Data {
    pub tasks: BTreeMap<Id, Task>,
    pub events: BTreeMap<Id, Event>,
    pub settings: Reg<Settings>,
}

impl Data {
    pub fn merge(&mut self, other: &Data) {
        for (id, theirs) in &other.tasks {
            match self.tasks.get_mut(id) {
                Some(ours) => ours.merge(theirs),
                None => {
                    let mut new = theirs.clone();
                    new.scrub();
                    self.tasks.insert(id.clone(), new);
                }
            }
        }
        for (id, event) in &other.events {
            self.events.entry(id.clone()).or_insert_with(|| event.clone());
        }
        self.settings.merge(&other.settings);
    }

    /// A stamp later than every one this device has seen, whatever its clock says
    pub fn stamp(&self, now: Now, device: &str) -> Stamp {
        let tasks = self.tasks.values().flat_map(|t| {
            let steps = t.steps.values().flat_map(|s| [&s.text.at, &s.order.at, &s.done.at]);
            [&t.title.at, &t.due.at, &t.energy.at, &t.link.at, &t.done.at].into_iter().chain(steps)
        });
        let latest = tasks.chain([&self.settings.at]).max();
        let (ms, n) = match latest {
            Some(seen) if seen.ms >= now.ms => (seen.ms, seen.n + 1),
            _ => (now.ms, 0),
        };
        Stamp { ms, n, device: device.to_string() }
    }

    /// An id no device has used
    fn fresh(at: &Stamp) -> Id {
        format!("{}-{}-{}", at.ms, at.n, at.device)
    }

    pub fn add_task(&mut self, now: Now, device: &str, title: &str, due: Option<Due>, link: &str) -> Id {
        let at = self.stamp(now, device);
        let id = Self::fresh(&at);
        let reg = |v: String| Reg { v, at: at.clone() };
        let task = Task {
            created: at.ms,
            title: reg(title.to_string()),
            due: Reg { v: due, at: at.clone() },
            energy: Reg { v: 2, at: at.clone() },
            link: reg(link.to_string()),
            done: Reg { v: None, at: at.clone() },
            ..Task::default()
        };
        self.tasks.insert(id.clone(), task);
        id
    }

    /// Adds a step at the end, or before `before`: how a step is made smaller.
    pub fn add_step(&mut self, now: Now, device: &str, task: &str, text: &str, before: Option<&str>) {
        let at = self.stamp(now, device);
        let Some(found) = self.tasks.get_mut(task) else { return };
        let steps = found.steps();
        let spot = before.and_then(|before| steps.iter().position(|(id, _)| *id == before));
        let order = match spot {
            Some(i) => {
                let next = steps[i].1.order.v;
                let previous = if i == 0 { 0 } else { steps[i - 1].1.order.v };
                previous + (next - previous) / 2
            }
            None => steps.last().map_or(0, |(_, step)| step.order.v) + (1 << 32),
        };
        let step = Step {
            text: Reg { v: text.to_string(), at: at.clone() },
            order: Reg { v: order, at: at.clone() },
            done: Reg { v: None, at: at.clone() },
            deleted: false,
        };
        found.steps.insert(Self::fresh(&at), step);
    }

    pub fn log(&mut self, now: Now, device: &str, kind: Kind, task: &str, xp: u32) {
        let id = format!("{}-{device}-{task}-{kind:?}", now.ms);
        self.events.insert(id, Event { at: now.ms, kind, task: task.to_string(), xp });
    }

    pub fn delete(&mut self, task: &str) {
        if let Some(task) = self.tasks.get_mut(task) {
            task.deleted = true;
            task.scrub();
        }
    }

    /// This device's files in Drive, by name: its state, and a log per month
    pub fn files(&self, device: &str) -> Vec<(String, String)> {
        let state = Data { events: BTreeMap::new(), ..self.clone() };
        let mut months: BTreeMap<String, Data> = BTreeMap::new();
        for (id, event) in &self.events {
            let name = month((event.at / DAY) as i64);
            months.entry(name).or_default().events.insert(id.clone(), event.clone());
        }
        let json = |data: &Data| serde_json::to_string(data).unwrap_or_default();
        let mut files = vec![(format!("state-{device}.json"), json(&state))];
        files.extend(months.iter().map(|(month, data)| (format!("log-{month}-{device}.json"), json(data))));
        files
    }

    /// Takes in a file or a backup. False if it cannot be read.
    pub fn take_in(&mut self, json: &str) -> bool {
        serde_json::from_str::<Data>(json).map(|other| self.merge(&other)).is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(ms: u64) -> Now {
        Now { ms, offset: 0 }
    }

    #[test]
    fn devices_converge() {
        let mut phone = Data::default();
        let task = phone.add_task(at(1000), "phone", "Slides", None, "");
        phone.add_step(at(1001), "phone", &task, "Open the file", None);
        let mut laptop = phone.clone();
        // Both rename it; the laptop later. The phone adds a smaller step.
        let stamp = phone.stamp(at(2000), "phone");
        phone.tasks.get_mut(&task).unwrap().title = Reg { v: "Phone".into(), at: stamp };
        let stamp = laptop.stamp(at(3000), "laptop");
        laptop.tasks.get_mut(&task).unwrap().title = Reg { v: "Laptop".into(), at: stamp };
        let first = phone.tasks[&task].next_step().unwrap().0.clone();
        phone.add_step(at(4000), "phone", &task, "Find the file", Some(&first));
        phone.log(at(5000), "phone", Kind::Started, &task, 2);

        let (mut a, mut b) = (phone.clone(), laptop.clone());
        a.merge(&laptop);
        b.merge(&phone);
        b.merge(&phone);
        assert_eq!(a, b);
        assert_eq!(a.tasks[&task].title.v, "Laptop");
        assert_eq!(a.tasks[&task].next_step().unwrap().1.text.v, "Find the file");
        assert_eq!(a.events.len(), 1);
    }

    #[test]
    fn deletion_holds_and_empties() {
        let mut phone = Data::default();
        let task = phone.add_task(at(1000), "phone", "Secret", None, "");
        let old = phone.clone();
        phone.delete(&task);
        phone.merge(&old);
        assert!(phone.tasks[&task].deleted);
        assert!(!phone.files("phone")[0].1.contains("Secret"));
    }

    #[test]
    fn a_slow_clock_still_wins_what_it_saw() {
        let mut data = Data::default();
        let task = data.add_task(at(9000), "fast", "A", None, "");
        let stamp = data.stamp(at(10), "slow");
        assert!(stamp > data.tasks[&task].title.at);
    }

    #[test]
    fn files_hold_everything() {
        let mut data = Data::default();
        let task = data.add_task(at(1000), "phone", "A", None, "");
        data.log(at(2000), "phone", Kind::Done, &task, 10);
        let mut other = Data::default();
        for (_, text) in data.files("phone") {
            assert!(other.take_in(&text));
        }
        assert_eq!(other, data);
    }
}

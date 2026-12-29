//! Which single step to show now.

use crate::data::{Data, Id, Kind, Reg, Task};
use crate::reward;
use crate::time::{Now, HOUR, MINUTE};

#[derive(Debug, Clone, PartialEq)]
pub struct Card {
    pub task: Id,
    /// None when the task has no steps, and is itself the step
    pub step: Option<Id>,
    pub text: String,
    pub title: String,
    pub link: String,
}

/// The energy of the latest check-in, while it still says something
pub fn energy(data: &Data, now: Now) -> Option<u8> {
    let recent = data.events.values().filter(|e| now.ms.saturating_sub(e.at) < 6 * HOUR);
    let checks = recent.filter_map(|e| match e.kind {
        Kind::Energy(level) => Some((e.at, level)),
        _ => None,
    });
    checks.max().map(|(_, level)| level)
}

/// Whether the user put the task aside a moment ago
fn set_aside(data: &Data, task: &str, now: Now) -> bool {
    data.events.values().filter(|e| e.task == task).any(|e| {
        let for_ms = match e.kind {
            Kind::Skipped => HOUR,
            Kind::Snoozed => 15 * MINUTE,
            _ => return false,
        };
        // Starting it afterwards takes it back.
        let started = data.events.values().any(|s| s.task == task && s.kind == Kind::Started && s.at > e.at);
        now.ms.saturating_sub(e.at) < for_ms && !started
    })
}

/// What happens at a set time is not a step before its day.
fn not_yet(task: &Task, now: Now) -> bool {
    task.due.v.is_some_and(|due| due.minute.is_some() && due.day > now.day())
}

/// Open tasks, the most fitting first
pub fn ranked(data: &Data, now: Now) -> Vec<(&Id, &Task)> {
    let low = energy(data, now) == Some(1);
    let mut tasks: Vec<_> = data.tasks.iter().filter(|(_, task)| task.open()).collect();
    tasks.sort_by_key(|(id, task)| {
        let due = task.due.v.map_or(i64::MAX, |due| due.day);
        let urgency = match due.saturating_sub(now.day()) {
            ..=0 => 0,
            1..=3 => 1,
            _ => 2,
        };
        // On a low day what costs little comes first.
        let cost = if low { task.energy.v } else { 0 };
        (urgency, cost, due, task.created, (*id).clone())
    });
    tasks
}

pub fn card(data: &Data, now: Now, with_set_aside: bool) -> Option<Card> {
    let (id, task) = ranked(data, now)
        .into_iter()
        .find(|(id, task)| !not_yet(task, now) && (with_set_aside || !set_aside(data, id, now)))?;
    let step = task.next_step();
    Some(Card {
        task: id.clone(),
        step: step.map(|(id, _)| id.clone()),
        text: step.map_or_else(|| task.title.v.clone(), |(_, step)| step.text.v.clone()),
        title: task.title.v.clone(),
        link: task.link.v.clone(),
    })
}

/// Puts a smaller first step before the one on the card. A task that had no
/// steps stays as the step after it.
pub fn smaller(data: &mut Data, now: Now, device: &str, card: &Card, text: &str) {
    let before = match &card.step {
        Some(step) => Some(step.clone()),
        None => {
            data.add_step(now, device, &card.task, &card.title, None);
            data.tasks.get(&card.task).and_then(|t| t.next_step()).map(|(id, _)| id.clone())
        }
    };
    data.add_step(now, device, &card.task, text, before.as_deref());
}

/// Marks the card's step done, and its task with the last one. Gives the XP.
pub fn finish(data: &mut Data, now: Now, device: &str, card: &Card) -> u32 {
    let at = data.stamp(now, device);
    let low = energy(data, now);
    let Some(task) = data.tasks.get_mut(&card.task).filter(|t| t.open()) else { return 0 };
    let done = Reg { v: Some(now.ms), at };
    if let Some(step) = card.step.as_ref().and_then(|id| task.steps.get_mut(id)) {
        if step.done.v.is_some() {
            return 0;
        }
        step.done = done.clone();
    }
    if task.next_step().is_none() {
        task.done = done;
    }
    let xp = reward::done_xp(task.energy.v, low);
    data.log(now, device, Kind::Done, &card.task, xp);
    xp
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::Due;
    use crate::time::DAY;

    #[test]
    fn due_first_and_not_now_swaps() {
        let now = Now { ms: 100 * DAY, offset: 0 };
        let mut data = Data::default();
        data.add_task(now, "a", "Someday", None, "");
        let soon = data.add_task(now, "a", "Essay", Some(Due { day: 101, minute: None }), "");
        assert_eq!(card(&data, now, false).unwrap().title, "Essay");
        data.log(now, "a", Kind::Skipped, &soon, 0);
        assert_eq!(card(&data, now, false).unwrap().title, "Someday");
        assert_eq!(card(&data, now, true).unwrap().title, "Essay");
        let later = Now { ms: now.ms + 2 * HOUR, offset: 0 };
        assert_eq!(card(&data, later, false).unwrap().title, "Essay");
        data.add_task(now, "a", "Dentist", Some(Due { day: 101, minute: Some(900) }), "");
        assert_eq!(card(&data, later, false).unwrap().title, "Essay", "not before its day");
    }
}

#[cfg(test)]
mod step_tests {
    use super::*;
    use crate::time::DAY;

    #[test]
    fn smaller_then_done_keeps_the_task() {
        let now = Now { ms: 100 * DAY, offset: 0 };
        let mut data = Data::default();
        data.add_task(now, "a", "Write report", None, "");
        let first = card(&data, now, false).unwrap();
        smaller(&mut data, now, "a", &first, "Open the file");
        let small = card(&data, now, false).unwrap();
        assert_eq!(small.text, "Open the file");
        finish(&mut data, now, "a", &small);
        let rest = card(&data, now, false).unwrap();
        assert_eq!(rest.text, "Write report");
        finish(&mut data, now, "a", &rest);
        assert_eq!(card(&data, now, false), None);
    }
}

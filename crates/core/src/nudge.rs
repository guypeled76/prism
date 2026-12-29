//! The reminders of the coming days, worked out ahead: nothing of the app runs
//! when one is due, so the device is handed their times and words.

use serde::Serialize;

use crate::data::Data;
use crate::plan;
use crate::time::{Now, DAY, MINUTE};

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Nudge {
    pub id: String,
    pub at: u64,
    pub title: String,
    pub body: String,
    pub task: String,
}

#[derive(Debug, Serialize)]
pub struct Schedule {
    pub nudges: Vec<Nudge>,
    /// Tasks still open, so that a snoozed nudge of a finished one is dropped
    pub open: Vec<String>,
}

const DAYS: i64 = 3;
/// When the user may be free, in minutes since midnight
const WINDOWS: [u16; 3] = [10 * 60, 14 * 60, 18 * 60];

fn quiet(from: u16, to: u16, minute: u16) -> bool {
    if from <= to {
        (from..to).contains(&minute)
    } else {
        minute >= from || minute < to
    }
}

pub fn schedule(data: &Data, now: Now) -> Schedule {
    let settings = data.settings.v;
    let open: Vec<String> = data.tasks.iter().filter(|(_, t)| t.open()).map(|(id, _)| id.clone()).collect();
    let mut nudges = Vec::new();
    let card = plan::card(data, now, true);
    for day in now.day()..now.day() + DAYS {
        if !settings.nudges {
            break;
        }
        let mut today = Vec::new();
        // Before what happens at a set time. These are wanted even in quiet hours.
        for (id, task) in data.tasks.iter().filter(|(_, t)| t.open()) {
            let Some(due) = task.due.v.filter(|due| due.day == day) else { continue };
            let (at, title) = match due.minute {
                Some(minute) => (now.at(day, minute).saturating_sub(10 * MINUTE), "In 10 minutes"),
                None if !quiet(settings.quiet_from, settings.quiet_to, 9 * 60) => (now.at(day, 9 * 60), "For today"),
                None => continue,
            };
            today.push((0, at, title, task.title.v.clone(), id.clone()));
        }
        if let Some(card) = &card {
            for minute in WINDOWS {
                if !quiet(settings.quiet_from, settings.quiet_to, minute) {
                    let body = format!("Next tiny step: {}", card.text);
                    today.push((1, now.at(day, minute), "Got 5 minutes?", body, card.task.clone()));
                }
            }
        }
        // Set times are kept before the others when the cap is reached.
        today.sort_by_key(|n| (n.0, n.1));
        today.truncate(usize::from(settings.cap));
        for (_, at, title, body, task) in today {
            if at > now.ms && at < now.ms + DAYS as u64 * DAY {
                let id = format!("{at}-{task}");
                nudges.push(Nudge { id, at, title: title.into(), body, task });
            }
        }
    }
    nudges.sort_by_key(|n| n.at);
    Schedule { nudges, open }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{Due, Reg};
    use crate::time::HOUR;

    #[test]
    fn caps_and_quiet_hours() {
        let now = Now { ms: 100 * DAY, offset: 0 };
        let mut data = Data::default();
        assert!(schedule(&data, now).nudges.is_empty());
        data.add_task(now, "a", "Dentist", Some(Due { day: 100, minute: Some(900) }), "");
        let all = schedule(&data, now).nudges;
        assert_eq!(all[1].title, "Got 5 minutes?");
        assert!(all.iter().any(|n| n.at == now.ms + 14 * HOUR + 50 * MINUTE));
        data.settings = Reg { v: crate::data::Settings { cap: 1, ..Default::default() }, at: data.stamp(now, "a") };
        let capped = schedule(&data, now).nudges;
        assert_eq!(capped[0].title, "In 10 minutes");
        assert_eq!(capped.len(), 3, "one a day");
    }
}

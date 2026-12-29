//! Turns what the user typed into tasks, by rules: one input, split where they
//! clearly meant separate things, with a day and time taken out of each.

use crate::data::Due;
use crate::time::weekday;

#[derive(Debug, PartialEq)]
pub struct Fragment {
    pub title: String,
    pub due: Option<Due>,
}

const WEEKDAYS: [&str; 7] = ["monday", "tuesday", "wednesday", "thursday", "friday", "saturday", "sunday"];

fn clean(word: &str) -> String {
    word.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase()
}

/// `3pm`, `9:30am` or `15:00`
fn time(word: &str) -> Option<u16> {
    let (digits, half) = match word.strip_suffix("am") {
        Some(rest) => (rest, Some(0)),
        None => match word.strip_suffix("pm") {
            Some(rest) => (rest, Some(12)),
            None => (word, None),
        },
    };
    let (hour, minute) = match digits.split_once(':') {
        Some((hour, minute)) if minute.len() == 2 => (hour, minute.parse::<u16>().ok()?),
        Some(_) => return None,
        None if half.is_some() => (digits, 0),
        None => return None,
    };
    let mut hour = hour.parse::<u16>().ok()?;
    if let Some(half) = half {
        if !(1..=12).contains(&hour) {
            return None;
        }
        hour = hour % 12 + half;
    }
    (hour < 24 && minute < 60).then_some(hour * 60 + minute)
}

fn fragment(text: &str, today: i64) -> Option<Fragment> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let plain: Vec<String> = words.iter().map(|word| clean(word)).collect();
    let mut used = vec![false; words.len()];
    let (mut day, mut minute) = (None, None);
    for i in 0..words.len() {
        let found = match plain[i].as_str() {
            "today" | "tonight" => Some((today, 1)),
            "tomorrow" => Some((today + 1, 1)),
            "in" => plain.get(i + 1).and_then(|n| n.parse::<i64>().ok()).and_then(|n| {
                let each = match plain.get(i + 2)?.as_str() {
                    "day" | "days" => 1,
                    "week" | "weeks" => 7,
                    _ => return None,
                };
                (n <= 1000).then_some((today + n * each, 3))
            }),
            name => WEEKDAYS.iter().position(|&d| d == name).map(|wanted| {
                let ahead = (wanted as i64 - i64::from(weekday(today))).rem_euclid(7);
                (today + if ahead == 0 { 7 } else { ahead }, 1)
            }),
        };
        if let Some((found, length)) = found.filter(|_| day.is_none()) {
            day = Some(found);
            used[i..i + length].fill(true);
        } else if let Some(found) = time(&plain[i]).filter(|_| minute.is_none()) {
            minute = Some(found);
            used[i] = true;
        }
    }
    // "by friday" and "at 3pm" leave nothing behind.
    for i in (0..words.len().saturating_sub(1)).rev() {
        if used[i + 1] && matches!(plain[i].as_str(), "by" | "on" | "before" | "at" | "next" | "due") {
            used[i] = true;
        }
    }
    let kept: Vec<&str> = words.iter().zip(&used).filter(|(_, used)| !**used).map(|(w, _)| *w).collect();
    let title = kept.join(" ").trim_matches(|c: char| " ,.-".contains(c)).to_string();
    let due = day.or(minute.map(|_| today)).map(|day| Due { day, minute });
    // A date on its own is still something to keep.
    let title = if title.is_empty() { text.trim().to_string() } else { title };
    (!title.is_empty()).then_some(Fragment { title, due })
}

/// `today` is the day by the user's calendar.
pub fn parse(text: &str, today: i64) -> Vec<Fragment> {
    let text = text.replace(", also ", "\n").replace(". Also ", "\n").replace(';', "\n");
    text.lines().filter_map(|line| fragment(line, today)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_and_dates() {
        // A Tuesday
        let today = 20_816;
        let found = parse("dentist thursday at 3pm, also finish the slides by Monday; learn guitar", today);
        let due = |day, minute| Some(Due { day, minute });
        assert_eq!(found[0], Fragment { title: "dentist".into(), due: due(today + 2, Some(900)) });
        assert_eq!(found[1], Fragment { title: "finish the slides".into(), due: due(today + 6, None) });
        assert_eq!(found[2], Fragment { title: "learn guitar".into(), due: None });
        assert_eq!(parse("call mum in 2 weeks", today)[0].due, due(today + 14, None));
        assert_eq!(parse("tuesday", today)[0], Fragment { title: "tuesday".into(), due: due(today + 7, None) });
        assert!(parse("  \n ", today).is_empty());
    }
}

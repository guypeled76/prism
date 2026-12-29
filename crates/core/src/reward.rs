//! Effort XP and momentum. Nothing is ever taken away, and momentum drains
//! slowly without reaching zero.

use crate::data::{Data, Kind};
use crate::time::{Now, DAY};

/// XP for pressing Start: beginning is the hardest part
pub const START_XP: u32 = 2;
const MOST_A_DAY: u32 = 200;

/// XP for a finished step of a task of 1 to 3 dots, on a day of `energy`
pub fn done_xp(cost: u8, energy: Option<u8>) -> u32 {
    let base = 10 * u32::from(cost.clamp(1, 3));
    // The same work is worth more on a low day.
    if energy == Some(1) { base * 3 / 2 } else { base }
}

pub fn total(data: &Data) -> u32 {
    let mut days = std::collections::BTreeMap::<u64, u32>::new();
    for event in data.events.values() {
        *days.entry(event.at / DAY).or_default() += event.xp;
    }
    days.values().map(|&xp| xp.min(MOST_A_DAY)).sum()
}

/// From 0 to 100. Halves in four days without activity, but stays at 5.
pub fn momentum(data: &Data, now: Now) -> u8 {
    let added = data.events.values().filter_map(|event| {
        let points = match event.kind {
            Kind::Done => 15.0,
            Kind::Started => 5.0,
            _ => return None,
        };
        let age = now.ms.saturating_sub(event.at) as f64 / DAY as f64;
        Some(points * 0.5f64.powf(age / 4.0))
    });
    let mut any = false;
    let sum: f64 = added.inspect(|_| any = true).sum();
    if any { sum.clamp(5.0, 100.0).round() as u8 } else { 0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn momentum_never_resets() {
        let now = Now { ms: 0, offset: 0 };
        let mut data = Data::default();
        assert_eq!(momentum(&data, now), 0);
        data.log(now, "a", Kind::Done, "t", done_xp(2, Some(1)));
        assert_eq!(total(&data), 30);
        assert_eq!(momentum(&data, now), 15);
        assert_eq!(momentum(&data, Now { ms: 100 * DAY, offset: 0 }), 5);
    }
}

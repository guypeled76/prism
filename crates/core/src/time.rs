//! The user's calendar, from milliseconds since 1970 and their offset from UTC.

pub const MINUTE: u64 = 60_000;
pub const HOUR: u64 = 60 * MINUTE;
pub const DAY: u64 = 24 * HOUR;

/// A moment as the user's clock shows it
#[derive(Clone, Copy, Debug)]
pub struct Now {
    pub ms: u64,
    /// Minutes ahead of UTC
    pub offset: i32,
}

impl Now {
    fn local(self) -> i64 {
        self.ms as i64 + i64::from(self.offset) * MINUTE as i64
    }

    /// Days since 1970 by the user's calendar
    pub fn day(self) -> i64 {
        self.local().div_euclid(DAY as i64)
    }

    /// Minutes since midnight
    pub fn minute(self) -> u16 {
        (self.local().rem_euclid(DAY as i64) / MINUTE as i64) as u16
    }

    /// When the user's clock shows `minute` of `day`
    pub fn at(self, day: i64, minute: u16) -> u64 {
        let local = day * DAY as i64 + i64::from(minute) * MINUTE as i64;
        (local - i64::from(self.offset) * MINUTE as i64).max(0) as u64
    }
}

/// 0 is Monday
pub fn weekday(day: i64) -> u8 {
    (day + 3).rem_euclid(7) as u8
}

/// Year and month of a day since 1970, as `2026-12`
pub fn month(day: i64) -> String {
    // Howard Hinnant's civil_from_days
    let z = day + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calendar() {
        assert_eq!(weekday(0), 3, "1970 began on a Thursday");
        assert_eq!(month(0), "1970-01");
        // 29 December 2026, a Tuesday
        assert_eq!((month(20_816), weekday(20_816)), ("2026-12".to_string(), 1));
        let now = Now { ms: 20_816 * DAY + 23 * HOUR, offset: 120 };
        assert_eq!((now.day(), now.minute()), (20_817, 60));
        assert_eq!(now.at(now.day(), now.minute()), now.ms);
    }
}

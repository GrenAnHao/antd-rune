//! Pure-Rust proleptic Gregorian calendar date arithmetic, week/quarter calculation,
//! Buddhist Era (+543) conversion, and dayjs-compatible pattern formatting/parsing.

/// Pure-Rust `HH:MM:SS` value for `TimePicker` and `TimeRangePicker`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TimeValue {
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
}

impl TimeValue {
    pub const fn new(hour: u8, minute: u8, second: u8) -> Self {
        Self { hour: hour % 24, minute: minute % 60, second: second % 60 }
    }
    pub fn format_hms(self) -> String { format!("{:02}:{:02}:{:02}", self.hour, self.minute, self.second) }
    pub fn format_hm(self) -> String { format!("{:02}:{:02}", self.hour, self.minute) }
    pub fn format_hms_12(self) -> String {
        let pm = self.hour >= 12;
        let h12 = match self.hour % 12 { 0 => 12, h => h };
        format!("{h12:02}:{:02}:{:02} {}", self.minute, self.second, if pm { "PM" } else { "AM" })
    }
    pub fn format_hm_12(self) -> String {
        let pm = self.hour >= 12;
        let h12 = match self.hour % 12 { 0 => 12, h => h };
        format!("{h12:02}:{:02} {}", self.minute, if pm { "PM" } else { "AM" })
    }
}

/// Pure-Rust proleptic Gregorian calendar date (`YYYY-MM-DD`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CalendarDate {
    pub year: i32,
    pub month: u8,
    pub day: u8,
}

impl CalendarDate {
    pub const fn new(year: i32, month: u8, day: u8) -> Self {
        Self { year, month, day }
    }

    pub const fn is_leap_year(year: i32) -> bool {
        (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
    }

    pub const fn days_in_month(year: i32, month: u8) -> u8 {
        match month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 if Self::is_leap_year(year) => 29,
            2 => 28,
            _ => 30,
        }
    }

    /// Converts to civil day count relative to 1970-01-01 (Howard Hinnant algorithm).
    pub fn to_days(self) -> i64 {
        let y = self.year as i64 - i64::from(self.month <= 2);
        let era = y.div_euclid(400);
        let yoe = (y - era * 400) as u64;
        let m = self.month.clamp(1, 12) as u64;
        let d = self.day.clamp(1, 31) as u64;
        let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe as i64 - 719_468
    }

    pub fn from_days(z: i64) -> Self {
        let z2 = z + 719_468;
        let era = z2.div_euclid(146_097);
        let doe = (z2 - era * 146_097) as u64;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let y = yoe as i64 + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = (doy - (153 * mp + 2) / 5 + 1) as u8;
        let month = (if mp < 10 { mp + 3 } else { mp - 9 }) as u8;
        let year = (y + i64::from(month <= 2)) as i32;
        Self { year, month, day }
    }

    /// Day of week (`0 = Sunday .. 6 = Saturday`) via Sakamoto's algorithm.
    pub fn weekday(self) -> u8 {
        const T: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
        let mut y = self.year;
        let m = self.month.clamp(1, 12) as usize;
        if m < 3 {
            y -= 1;
        }
        ((y + y / 4 - y / 100 + y / 400 + T[m - 1] + self.day as i32).rem_euclid(7)) as u8
    }

    pub fn format_iso(self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }

    pub fn add_months(self, delta: i32) -> Self {
        let total = self.year * 12 + (self.month as i32 - 1) + delta;
        let year = total.div_euclid(12);
        let month = (total.rem_euclid(12) + 1) as u8;
        let day = self.day.min(Self::days_in_month(year, month));
        Self { year, month, day }
    }

    pub fn add_years(self, delta: i32) -> Self {
        let year = self.year + delta;
        let day = self.day.min(Self::days_in_month(year, self.month));
        Self { year, month: self.month, day }
    }

    /// Adds signed `delta` days using exact proleptic Gregorian civil-day arithmetic.
    pub fn add_days(self, delta: i32) -> Self {
        Self::from_days(self.to_days() + delta as i64)
    }

    /// Signed difference in whole days (`self - other`).
    pub fn diff_days(self, other: Self) -> i32 {
        (self.to_days() - other.to_days()) as i32
    }

    /// Zero-based month index (`year * 12 + (month - 1)`) for range comparisons.
    pub const fn month_index(self) -> i32 {
        self.year * 12 + (self.month as i32 - 1)
    }

    /// Quarter index (`1..=4`).
    pub const fn quarter(self) -> u8 {
        (self.month.saturating_sub(1) / 3) + 1
    }

    /// Sunday starting this date's week (`en_US` locale week).
    pub fn start_of_week(self) -> Self {
        self.start_of_week_with(0)
    }

    /// Saturday ending this date's week (`en_US` locale week).
    pub fn end_of_week(self) -> Self {
        self.end_of_week_with(0)
    }

    /// Locale-aware week start respecting `first_day_of_week` (`0 = Sun`, `1 = Mon`).
    pub fn start_of_week_with(self, first_day_of_week: u8) -> Self {
        let start = (first_day_of_week % 7) as i32;
        let offset = (self.weekday() as i32 - start).rem_euclid(7);
        self.add_days(-offset)
    }

    /// Locale-aware week end respecting `first_day_of_week` (`0 = Sun`, `1 = Mon`).
    pub fn end_of_week_with(self, first_day_of_week: u8) -> Self {
        self.start_of_week_with(first_day_of_week).add_days(6)
    }

    /// 1-based week of year matching dayjs `en_US` (`weekStart: Sunday`, week 1 contains Jan 1).
    pub fn week_of_year(self) -> u8 {
        self.week_of_year_with(0)
    }

    /// 1-based locale-aware week of year respecting `first_day_of_week`.
    pub fn week_of_year_with(self, first_day_of_week: u8) -> u8 {
        let wk_start = self.start_of_week_with(first_day_of_week);
        let dec26 = Self::new(wk_start.year, 12, 26);
        let target_year = if wk_start >= dec26 && wk_start.add_days(6).year > wk_start.year {
            let jan1_next = Self::new(wk_start.year + 1, 1, 1);
            return ((self.diff_days(jan1_next.start_of_week_with(first_day_of_week)) / 7) + 1).clamp(1, 53) as u8;
        } else {
            self.year
        };
        let jan1 = Self::new(target_year, 1, 1);
        let w1_start = jan1.start_of_week_with(first_day_of_week);
        ((wk_start.diff_days(w1_start) / 7) + 1).clamp(1, 53) as u8
    }

    pub const fn decade_start(self) -> i32 {
        self.year.div_euclid(10) * 10
    }

    pub const fn century_start(self) -> i32 {
        self.year.div_euclid(100) * 100
    }

    pub const fn buddhist_year(self) -> i32 {
        self.year + 543
    }

    pub fn month_name(month: u8) -> &'static str {
        const NAMES: [&str; 12] = [
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ];
        NAMES.get((month.saturating_sub(1) as usize).min(11)).copied().unwrap_or("Dec")
    }

    /// Formats using Ant Design / dayjs pattern tokens (`BBBB`, `YYYY`, `YY`, `MMM`, `MM`, `M`,
    /// `DD`, `D`, `wo`, `Q`, `HH`, `mm`, `ss`, and bracketed escapes like `[Q]`).
    pub fn format_pattern(self, pattern: &str, time: Option<TimeValue>, buddhist_era: bool) -> String {
        let tv = time.unwrap_or_default();
        let eff_year = if buddhist_era { self.buddhist_year() } else { self.year };
        let mut out = String::with_capacity(pattern.len() + 8);
        let bytes = pattern.as_bytes();
        let mut i = 0usize;
        while i < bytes.len() {
            if bytes[i] == b'[' {
                if let Some(end_rel) = pattern[i + 1..].find(']') {
                    out.push_str(&pattern[i + 1..i + 1 + end_rel]);
                    i += end_rel + 2;
                    continue;
                }
            }
            let rest = &pattern[i..];
            if rest.starts_with("BBBB") {
                out.push_str(&format!("{:04}", self.buddhist_year()));
                i += 4;
            } else if rest.starts_with("YYYY") {
                out.push_str(&format!("{eff_year:04}"));
                i += 4;
            } else if rest.starts_with("YY") {
                out.push_str(&format!("{:02}", eff_year.rem_euclid(100)));
                i += 2;
            } else if rest.starts_with("MMM") {
                out.push_str(Self::month_name(self.month));
                i += 3;
            } else if rest.starts_with("MM") {
                out.push_str(&format!("{:02}", self.month));
                i += 2;
            } else if rest.starts_with('M') {
                out.push_str(&self.month.to_string());
                i += 1;
            } else if rest.starts_with("DD") {
                out.push_str(&format!("{:02}", self.day));
                i += 2;
            } else if rest.starts_with('D') {
                out.push_str(&self.day.to_string());
                i += 1;
            } else if rest.starts_with("wo") {
                let w = self.week_of_year();
                let ord = ordinal_suffix(w);
                out.push_str(&format!("{w}{ord}"));
                i += 2;
            } else if rest.starts_with('Q') {
                out.push_str(&self.quarter().to_string());
                i += 1;
            } else if rest.starts_with("HH") {
                out.push_str(&format!("{:02}", tv.hour));
                i += 2;
            } else if rest.starts_with("mm") {
                out.push_str(&format!("{:02}", tv.minute));
                i += 2;
            } else if rest.starts_with("ss") {
                out.push_str(&format!("{:02}", tv.second));
                i += 2;
            } else if let Some(ch) = rest.chars().next() {
                out.push(ch);
                i += ch.len_utf8();
            } else {
                break;
            }
        }
        out
    }

    /// Parses user input according to one or more dayjs-style format patterns.
    pub fn parse_patterns(
        input: &str,
        patterns: &[&str],
        buddhist_era: bool,
    ) -> Option<(Self, Option<TimeValue>)> {
        let trimmed = input.trim();
        if trimmed.is_empty() {
            return None;
        }
        for pat in patterns {
            if let Some(parsed) = parse_single_pattern(trimmed, pat, buddhist_era) {
                return Some(parsed);
            }
        }
        None
    }
}

fn ordinal_suffix(n: u8) -> &'static str {
    if (11..=13).contains(&(n % 100)) {
        "th"
    } else {
        match n % 10 {
            1 => "st",
            2 => "nd",
            3 => "rd",
            _ => "th",
        }
    }
}

fn take_digits(s: &str, min_n: usize, max_n: usize) -> Option<(i32, usize)> {
    let mut len = 0usize;
    for (idx, b) in s.as_bytes().iter().enumerate() {
        if b.is_ascii_digit() && idx < max_n {
            len = idx + 1;
        } else {
            break;
        }
    }
    if len < min_n {
        return None;
    }
    let val = s[..len].parse::<i32>().ok()?;
    Some((val, len))
}

fn parse_single_pattern(
    input: &str,
    pattern: &str,
    buddhist_era: bool,
) -> Option<(CalendarDate, Option<TimeValue>)> {
    let (mut yr, mut yr2, mut yr_buddhist) = (None, None, false);
    let (mut mo, mut dy) = (None, Some(1u8));
    let mut has_day = false;
    let (mut hr, mut min, mut sec, mut has_time) = (0u8, 0u8, 0u8, false);

    let mut pi = 0usize;
    let mut si = 0usize;
    let pbytes = pattern.as_bytes();
    while pi < pbytes.len() {
        if pbytes[pi] == b'[' {
            if let Some(end_rel) = pattern[pi + 1..].find(']') {
                let lit = &pattern[pi + 1..pi + 1 + end_rel];
                if !input[si..].starts_with(lit) {
                    return None;
                }
                pi += end_rel + 2;
                si += lit.len();
                continue;
            }
        }
        let prest = &pattern[pi..];
        let srest = &input[si..];
        if prest.starts_with("BBBB") {
            let (v, n) = take_digits(srest, 4, 4)?;
            yr = Some(v - 543);
            yr_buddhist = true;
            pi += 4;
            si += n;
        } else if prest.starts_with("YYYY") {
            let (v, n) = take_digits(srest, 4, 4)?;
            yr = Some(if buddhist_era { v - 543 } else { v });
            yr_buddhist = buddhist_era;
            pi += 4;
            si += n;
        } else if prest.starts_with("YY") {
            let (v, n) = take_digits(srest, 2, 2)?;
            yr2 = Some(2000 + v);
            pi += 2;
            si += n;
        } else if prest.starts_with("MM") {
            let (v, n) = take_digits(srest, 1, 2)?;
            if !(1..=12).contains(&v) {
                return None;
            }
            mo = Some(v as u8);
            pi += 2;
            si += n;
        } else if prest.starts_with("DD") {
            let (v, n) = take_digits(srest, 1, 2)?;
            dy = Some(v as u8);
            has_day = true;
            pi += 2;
            si += n;
        } else if prest.starts_with("HH") {
            let (v, n) = take_digits(srest, 1, 2)?;
            if !(0..=23).contains(&v) {
                return None;
            }
            hr = v as u8;
            has_time = true;
            pi += 2;
            si += n;
        } else if prest.starts_with("mm") {
            let (v, n) = take_digits(srest, 1, 2)?;
            if !(0..=59).contains(&v) {
                return None;
            }
            min = v as u8;
            has_time = true;
            pi += 2;
            si += n;
        } else if prest.starts_with("ss") {
            let (v, n) = take_digits(srest, 1, 2)?;
            if !(0..=59).contains(&v) {
                return None;
            }
            sec = v as u8;
            has_time = true;
            pi += 2;
            si += n;
        } else if prest.starts_with('Q') {
            let (v, n) = take_digits(srest, 1, 1)?;
            if !(1..=4).contains(&v) {
                return None;
            }
            mo = Some(((v - 1) * 3 + 1) as u8);
            pi += 1;
            si += n;
        } else {
            let pch = prest.chars().next()?;
            let sch = srest.chars().next()?;
            if pch != sch {
                return None;
            }
            pi += pch.len_utf8();
            si += sch.len_utf8();
        }
    }
    if si != input.len() {
        return None;
    }
    let year = yr.or(yr2)?;
    let _ = yr_buddhist;
    let month = mo.unwrap_or(1);
    let day = dy.unwrap_or(1);
    let max_d = CalendarDate::days_in_month(year, month);
    if has_day && (day < 1 || day > max_d) {
        return None;
    }
    let date = CalendarDate::new(year, month, day.min(max_d));
    let tv = has_time.then_some(TimeValue::new(hr, min, sec));
    Some((date, tv))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calendar_date_arithmetic_week_quarter_buddhist_and_patterns() {
        assert!(CalendarDate::is_leap_year(2024));
        assert!(!CalendarDate::is_leap_year(2026));
        assert_eq!(CalendarDate::days_in_month(2024, 2), 29);
        assert_eq!(CalendarDate::days_in_month(2026, 2), 28);
        assert_eq!(CalendarDate::new(2026, 12, 12).weekday(), 6);
        assert_eq!(CalendarDate::new(2026, 12, 12).add_months(1), CalendarDate::new(2027, 1, 12));
        assert_eq!(CalendarDate::new(2026, 12, 12).add_months(12), CalendarDate::new(2027, 12, 12));
        assert_eq!(CalendarDate::new(2026, 12, 12).add_days(-7), CalendarDate::new(2026, 12, 5));
        assert_eq!(CalendarDate::new(2026, 12, 12).add_days(-12), CalendarDate::new(2026, 11, 30));
        assert_eq!(CalendarDate::new(2024, 2, 28).add_days(1), CalendarDate::new(2024, 2, 29));
        assert_eq!(CalendarDate::new(2024, 2, 28).add_days(2), CalendarDate::new(2024, 3, 1));
        assert_eq!(CalendarDate::new(2026, 12, 12).quarter(), 4);
        assert_eq!(CalendarDate::new(2026, 12, 12).week_of_year(), 50);
        assert_eq!(CalendarDate::new(2026, 12, 12).format_pattern("YYYY-wo", None, false), "2026-50th");
        assert_eq!(CalendarDate::new(2026, 10, 1).format_pattern("YYYY-[Q]Q", None, false), "2026-Q4");
        assert_eq!(CalendarDate::new(2024, 1, 1).format_pattern("BBBB-MM-DD", None, true), "2567-01-01");
        let parsed = CalendarDate::parse_patterns("01/02/2015", &["DD/MM/YYYY"], false);
        assert_eq!(parsed, Some((CalendarDate::new(2015, 2, 1), None)));
    }

    #[test]
    fn time_value_normalizes_and_formats_12_24_hour() {
        let t = TimeValue::new(25, 65, 70);
        assert_eq!(t, TimeValue { hour: 1, minute: 5, second: 10 });
        assert_eq!(t.format_hms(), "01:05:10");
        assert_eq!(t.format_hm_12(), "01:05 AM");
        assert_eq!(TimeValue::new(15, 4, 9).format_hms_12(), "03:04:09 PM");
    }
}

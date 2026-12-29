//! Dates as people type them, turned into the ones the app reads.

use chrono::{Datelike, Days, NaiveDate, NaiveDateTime, NaiveTime, Weekday};

/// `today`, `tomorrow`, `friday`, `+3`, `2027-01-15`, each with an optional time: `friday 14:30`. `none` takes the date away.
pub fn read(text: &str, today: NaiveDate) -> Result<String, String> {
    let text = text.trim().to_lowercase();
    if text == "none" {
        return Ok(String::new());
    }
    if let Ok(exact) = NaiveDateTime::parse_from_str(&text, "%Y-%m-%dt%H:%M") {
        return Ok(exact.format("%Y-%m-%dT%H:%M").to_string());
    }
    let (day, time) = match text.split_once(' ') {
        Some((day, time)) => (day, Some(NaiveTime::parse_from_str(time.trim(), "%H:%M").map_err(|_| wrong(&text))?)),
        None => (text.as_str(), None),
    };
    let date = self::day(day, today).ok_or_else(|| wrong(&text))?;
    Ok(match time {
        Some(time) => date.and_time(time).format("%Y-%m-%dT%H:%M").to_string(),
        None => date.format("%Y-%m-%d").to_string(),
    })
}

fn day(text: &str, today: NaiveDate) -> Option<NaiveDate> {
    if let Some(count) = text.strip_prefix('+') {
        return today.checked_add_days(Days::new(count.parse().ok()?));
    }
    match text {
        "today" => Some(today),
        "tomorrow" => today.checked_add_days(Days::new(1)),
        _ => match text.parse::<Weekday>() {
            // The day itself means the next one, a week from now.
            Ok(weekday) => {
                let wait = (weekday.num_days_from_monday() + 6 - today.weekday().num_days_from_monday()) % 7 + 1;
                today.checked_add_days(Days::new(wait.into()))
            }
            Err(_) => NaiveDate::parse_from_str(text, "%Y-%m-%d").ok(),
        },
    }
}

fn wrong(text: &str) -> String {
    format!("\"{text}\" is not a date. Write today, tomorrow, friday, +3 or 2027-01-15, with a time if you want one: \"friday 14:30\".")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates() {
        let tuesday = NaiveDate::from_ymd_opt(2026, 12, 29).unwrap();
        for (typed, expected) in [
            ("today", "2026-12-29"),
            ("Tomorrow", "2026-12-30"),
            ("friday", "2027-01-01"),
            ("mon", "2027-01-04"),
            ("tuesday", "2027-01-05"),
            ("+3", "2027-01-01"),
            ("2027-01-15", "2027-01-15"),
            ("2027-01-15T14:30", "2027-01-15T14:30"),
            ("friday 9:05", "2027-01-01T09:05"),
            ("none", ""),
        ] {
            assert_eq!(read(typed, tuesday).as_deref(), Ok(expected), "{typed}");
        }
        for typed in ["", "soon", "2027-02-30", "friday 25:00", "+", "+99999999999"] {
            assert!(read(typed, tuesday).is_err(), "{typed}");
        }
    }
}

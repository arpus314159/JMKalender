#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IcsEvent {
    pub uid: String,
    pub summary: String,
    pub dtstart: String,
    pub dtend: String,
    pub location: String,
    pub description: String,
    pub rrule: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RruleOptions {
    pub freq: String,
    pub interval: u32,
    pub count: Option<usize>,
    pub until: Option<String>,
    pub byday: Vec<String>,
}

/// Unfold baris iCalendar RFC 5545 (CRLF/LF diikuti spasi atau tab).
pub fn unfold_ics(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut first = true;
    for raw_line in input.split('\n') {
        let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
        if !first && (line.starts_with(' ') || line.starts_with('\t')) {
            out.push_str(&line[1..]);
        } else {
            if !first {
                out.push('\n');
            }
            out.push_str(line);
            first = false;
        }
    }
    out
}

/// Unescape nilai teks iCalendar (\n, \N, \,, \;, \\).
pub fn unescape_ics_text(val: &str) -> String {
    let mut out = String::with_capacity(val.len());
    let mut chars = val.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') | Some('N') => out.push('\n'),
                Some(',') => out.push(','),
                Some(';') => out.push(';'),
                Some('\\') => out.push('\\'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// Parse seluruh blok VEVENT dari teks .ics.
pub fn parse_ics_events(ics: &str) -> Vec<IcsEvent> {
    let unfolded = unfold_ics(ics);
    let mut events = Vec::new();
    let mut current: Option<IcsEvent> = None;

    for line in unfolded.lines() {
        let trimmed = line.trim();
        if trimmed.eq_ignore_ascii_case("BEGIN:VEVENT") {
            current = Some(IcsEvent {
                uid: String::new(),
                summary: String::new(),
                dtstart: String::new(),
                dtend: String::new(),
                location: String::new(),
                description: String::new(),
                rrule: String::new(),
            });
            continue;
        }
        if trimmed.eq_ignore_ascii_case("END:VEVENT") {
            if let Some(ev) = current.take() {
                events.push(ev);
            }
            continue;
        }
        let Some(ev) = current.as_mut() else { continue };
        let Some((raw_key, raw_val)) = line.split_once(':') else { continue };
        let key_name = raw_key.split(';').next().unwrap_or(raw_key).to_ascii_uppercase();
        let val = raw_val.trim();

        match key_name.as_str() {
            "UID" => ev.uid = val.to_string(),
            "SUMMARY" => ev.summary = unescape_ics_text(val),
            "DTSTART" => ev.dtstart = val.to_string(),
            "DTEND" => ev.dtend = val.to_string(),
            "LOCATION" => ev.location = unescape_ics_text(val),
            "DESCRIPTION" => ev.description = unescape_ics_text(val),
            "RRULE" => ev.rrule = val.to_string(),
            _ => {}
        }
    }
    events
}

pub fn parse_rrule(rrule: &str) -> Option<RruleOptions> {
    let mut freq: Option<String> = None;
    let mut interval: u32 = 1;
    let mut count: Option<usize> = None;
    let mut until: Option<String> = None;
    let mut byday: Vec<String> = Vec::new();

    for part in rrule.split(';') {
        let Some((k, v)) = part.split_once('=') else { continue };
        let key = k.trim().to_ascii_uppercase();
        let val = v.trim();
        match key.as_str() {
            "FREQ" => {
                let f = val.to_ascii_uppercase();
                if matches!(
                    f.as_str(),
                    "SECONDLY" | "MINUTELY" | "HOURLY" | "DAILY" | "WEEKLY" | "MONTHLY" | "YEARLY"
                ) {
                    freq = Some(f);
                }
            }
            "INTERVAL" => {
                if let Ok(n) = val.parse::<u32>() {
                    if n > 0 {
                        interval = n;
                    }
                }
            }
            "COUNT" => {
                if let Ok(n) = val.parse::<usize>() {
                    count = Some(n);
                }
            }
            "UNTIL" => {
                if !val.is_empty() {
                    until = Some(val.to_string());
                }
            }
            "BYDAY" => {
                byday = val
                    .split(',')
                    .map(|d| d.trim().to_ascii_uppercase())
                    .filter(|d| !d.is_empty())
                    .collect();
            }
            _ => {}
        }
    }

    Some(RruleOptions {
        freq: freq?,
        interval,
        count,
        until,
        byday,
    })
}

/// Cek apakah RRULE valid secara dasar (punya FREQ yang dikenali RFC 5545).
pub fn is_valid_rrule(rrule: &str) -> bool {
    parse_rrule(rrule).is_some()
}

fn is_leap(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
}

fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => if is_leap(year) { 29 } else { 28 },
        _ => 30,
    }
}

fn parse_yyyymmdd(dtstart: &str) -> Option<(i32, u32, u32, String)> {
    let date_part = dtstart.split('T').next()?.trim();
    if date_part.len() < 8 {
        return None;
    }
    let y: i32 = date_part[0..4].parse().ok()?;
    let m: u32 = date_part[4..6].parse().ok()?;
    let d: u32 = date_part[6..8].parse().ok()?;
    let suffix = if dtstart.len() > 8 {
        dtstart[8..].to_string()
    } else {
        String::new()
    };
    Some((y, m, d, suffix))
}

fn add_days(mut y: i32, mut m: u32, mut d: u32, delta_days: i64) -> (i32, u32, u32) {
    let mut rem = delta_days;
    while rem > 0 {
        let dim = days_in_month(y, m) as i64;
        let left = dim - (d as i64) + 1;
        if rem >= left {
            rem -= left;
            d = 1;
            if m == 12 {
                m = 1;
                y += 1;
            } else {
                m += 1;
            }
        } else {
            d = (d as i64 + rem) as u32;
            rem = 0;
        }
    }
    (y, m, d)
}

/// Ekspansi RRULE dasar (DAILY, WEEKLY, MONTHLY, YEARLY) dengan batas aman `max_occurrences`.
pub fn expand_rrule_dates(dtstart: &str, rrule: &str, max_occurrences: usize) -> Vec<String> {
    let Some(opts) = parse_rrule(rrule) else {
        return Vec::new();
    };
    let Some((start_y, start_m, start_d, suffix)) = parse_yyyymmdd(dtstart) else {
        return Vec::new();
    };

    let limit = opts
        .count
        .map(|c| c.min(max_occurrences))
        .unwrap_or(max_occurrences);
    if limit == 0 {
        return Vec::new();
    }

    let until_key: Option<String> = opts
        .until
        .as_deref()
        .and_then(|u| u.split('T').next())
        .map(|s| s.chars().filter(|c| c.is_ascii_digit()).take(8).collect());

    let mut out = Vec::with_capacity(limit);
    let step = opts.interval.max(1) as i64;

    for idx in 0..limit {
        let (y, m, d) = match opts.freq.as_str() {
            "DAILY" => add_days(start_y, start_m, start_d, (idx as i64) * step),
            "WEEKLY" => add_days(start_y, start_m, start_d, (idx as i64) * step * 7),
            "MONTHLY" => {
                let total_months = (start_y * 12 + (start_m as i32 - 1)) + (idx as i32) * (step as i32);
                let ny = total_months.div_euclid(12);
                let nm = total_months.rem_euclid(12) as u32 + 1;
                let nd = start_d.min(days_in_month(ny, nm));
                (ny, nm, nd)
            }
            "YEARLY" => {
                let ny = start_y + (idx as i32) * (step as i32);
                let nd = start_d.min(days_in_month(ny, start_m));
                (ny, start_m, nd)
            }
            _ => add_days(start_y, start_m, start_d, (idx as i64) * step),
        };

        let date_str = format!("{:04}{:02}{:02}", y, m, d);
        if let Some(ref u_key) = until_key {
            if date_str.as_str() > u_key.as_str() {
                break;
            }
        }
        out.push(format!("{date_str}{suffix}"));
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_unfold_and_parse_ics() {
        let sample = "BEGIN:VCALENDAR\r\n\
BEGIN:VEVENT\r\n\
UID:abc-123\r\n\
SUMMARY:Meeting Tim \x20JMKalender\r\n\
DTSTART;TZID=Asia/Jakarta:20261220T090000\r\n\
DTEND;TZID=Asia/Jakarta:20261220T100000\r\n\
LOCATION:Ngawi\\, Jawa Timur\r\n\
DESCRIPTION:Bahas rilis\\nLanjut ngopi\r\n\
RRULE:FREQ=WEEKLY;BYDAY=MO,WE\r\n\
END:VEVENT\r\n\
END:VCALENDAR\r\n";

        let evs = parse_ics_events(sample);
        assert_eq!(evs.len(), 1);
        assert_eq!(evs[0].uid, "abc-123");
        assert_eq!(evs[0].summary, "Meeting Tim  JMKalender");
        assert_eq!(evs[0].location, "Ngawi, Jawa Timur");
        assert_eq!(evs[0].description, "Bahas rilis\nLanjut ngopi");
        assert!(is_valid_rrule(&evs[0].rrule));
    }

    #[test]
    fn test_invalid_rrule() {
        assert!(!is_valid_rrule("INTERVAL=2"));
        assert!(!is_valid_rrule("FREQ=BIWEEKLY"));
        assert!(is_valid_rrule("FREQ=DAILY;COUNT=5"));
    }

    #[test]
    fn test_expand_rrule_count_and_until() {
        let dates = expand_rrule_dates("20261220T090000Z", "FREQ=DAILY;INTERVAL=2;COUNT=4", 10);
        assert_eq!(
            dates,
            vec![
                "20261220T090000Z",
                "20261222T090000Z",
                "20261224T090000Z",
                "20261226T090000Z",
            ]
        );

        let until_dates = expand_rrule_dates(
            "20260131",
            "FREQ=MONTHLY;UNTIL=20260430",
            10,
        );
        assert_eq!(
            until_dates,
            vec!["20260131", "20260228", "20260331", "20260430"]
        );
    }
}

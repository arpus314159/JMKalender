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

/// Cek apakah RRULE valid secara dasar (punya FREQ yang dikenali RFC 5545).
pub fn is_valid_rrule(rrule: &str) -> bool {
    let mut has_valid_freq = false;
    for part in rrule.split(';') {
        if let Some((k, v)) = part.split_once('=') {
            if k.trim().eq_ignore_ascii_case("FREQ") {
                has_valid_freq = matches!(
                    v.trim().to_ascii_uppercase().as_str(),
                    "SECONDLY" | "MINUTELY" | "HOURLY" | "DAILY" | "WEEKLY" | "MONTHLY" | "YEARLY"
                );
            }
        }
    }
    has_valid_freq
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_unfold_and_parse_ics() {
        let sample = "BEGIN:VCALENDAR\r\n\
BEGIN:VEVENT\r\n\
UID:abc-123\r\n\
SUMMARY:Meeting Tim \r\n\
\x20JMKalender\r\n\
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
        assert_eq!(evs[0].summary, "Meeting Tim JMKalender");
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
}

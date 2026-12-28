//! How a time is written: "2026-12-26T01:02:03Z"; and how long ago that is, as `kubectl` says it.

/// Milliseconds since 1970, written; and back. (0: that is no time.)
pub fn written(ms: u64) -> String {
    let (days, s) = (ms / 86_400_000 + 719_468, ms / 1000 % 86_400);
    let (era, doe) = (days / 146_097, days % 146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (day, month) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    format!("{:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z", yoe + era * 400 + u64::from(month <= 2), s / 3600, s / 60 % 60, s % 60)
}
pub fn read(date: &str) -> u64 {
    let n: Vec<u64> = date.split(|c: char| !c.is_ascii_digit()).filter(|one| !one.is_empty()).filter_map(|one| one.parse().ok()).collect();
    let [year, month, day, h, m, s, ..] = n[..] else { return 0 };
    if year < 1970 || !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return 0;
    }
    let (year, month) = if month <= 2 { (year - 1, month + 9) } else { (year, month - 3) };
    let doe = year % 400 * 365 + year % 400 / 4 - year % 400 / 100 + (153 * month + 2) / 5 + day - 1;
    ((year / 400 * 146_097 + doe - 719_468) * 86_400 + h * 3600 + m * 60 + s) * 1000
}

/// How long that is, in as few words as `kubectl` has for it (`HumanDuration` there).
pub fn for_people(s: u64) -> String {
    let (m, h) = (s / 60, s / 3600);
    let two = |a: u64, unit: &str, b: u64, smaller: &str| if b == 0 { format!("{a}{unit}") } else { format!("{a}{unit}{b}{smaller}") };
    match (s, m, h) {
        (0..=119, _, _) => format!("{s}s"),
        (_, 0..=9, _) => two(m, "m", s % 60, "s"),
        (_, 10..=179, _) => format!("{m}m"),
        (_, _, 0..=7) => two(h, "h", m % 60, "m"),
        (_, _, 8..=47) => format!("{h}h"),
        (_, _, 48..=191) => two(h / 24, "d", h % 24, "h"),
        (_, _, 192..=17_519) => format!("{}d", h / 24),
        _ => two(h / 24 / 365, "y", h / 24 % 365, "d"),
    }
}
/// How long ago that was.
pub fn ago(now: u64, date: &str) -> String {
    match read(date) {
        0 => "<unknown>".into(),
        then => for_people(now.saturating_sub(then) / 1000),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_time_is_read_as_it_was_written() {
        for (ms, is) in [(0, "1970-01-01T00:00:00Z"), (1_582_934_400_000, "2020-02-29T00:00:00Z"), (1_798_246_923_000, "2026-12-26T01:02:03Z"), (4_107_542_399_000, "2100-02-28T23:59:59Z")] {
            assert_eq!((written(ms).as_str(), read(is)), (is, ms));
        }
        assert_eq!(read("2026-12-26T01:02:03.456789Z"), 1_798_246_923_000);
        assert_eq!((read(""), read("yesterday"), read("2026-13-01T00:00:00Z")), (0, 0, 0));
    }

    #[test]
    fn how_long_ago_is_said_as_kubectl_does() {
        for (s, is) in [(119, "119s"), (120, "2m"), (125, "2m5s"), (600, "10m"), (10_799, "179m"), (10_860, "3h1m"), (28_800, "8h"), (172_800, "2d"), (176_400, "2d1h"), (864_000, "10d"), (63_072_000, "2y"), (63_158_400, "2y1d")] {
            assert_eq!(for_people(s), is);
        }
    }
}

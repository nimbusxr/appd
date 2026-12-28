//! Answers a condition: does whoever is asking hold a certificate? The safety team's component.
//! What for is the name it is installed under. Configuration: `until`, { "<account>": "<the last
//! day it is good for, 2027-03-31>" }. The day is asked of the clock each time, so a certificate
//! runs out by itself, on a device with no signal too.
use appd::*;

component!(handle);

/// The first moment after a day, in milliseconds since 1970 (Howard Hinnant's algorithm).
fn after(day: &str) -> Option<u64> {
    let parts: Vec<i64> = day.split('-').map(|p| p.parse().ok()).collect::<Option<_>>()?;
    let [y, m, d] = parts[..] else { return None };
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    u64::try_from((era * 146_097 + doe - 719_468 + 1) * 86_400_000).ok()
}

fn handle(r: &Request) -> Result {
    match r.target() {
        ("Certified", "holds") => {
            let until = r.condition().subject.and_then(|who| after(&text(&config()["until"][who])));
            holds(until.is_some_and(|until| now() < until))
        }
        _ => unknown(r),
    }
}

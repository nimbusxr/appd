//! Numbers that are exact: fractions of whole numbers of any length. What people type has an end, and +, −, × and ÷
//! of fractions are fractions again: 0.1 + 0.2 is 0.3, and 1 ÷ 3 × 3 is 1. Only what is shown is ever rounded.
use std::cmp::Ordering;

const NINE: u64 = 1_000_000_000;
/// A number longer than this (about two thousand digits, both halves together) is not worked with.
const LONGEST: usize = 220;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wrong {
    ByZero,
    TooLong,
}

/// A whole number, nine digits at a time, the last of them first. Zero has none.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Whole(Vec<u32>);

impl Whole {
    fn read(digits: &str) -> Whole {
        Whole(digits.as_bytes().rchunks(9).map(|nine| nine.iter().fold(0, |n, digit| n * 10 + u32::from(digit - b'0'))).collect()).trimmed()
    }
    fn write(&self) -> String {
        let first = self.0.last().map_or("0".to_string(), u32::to_string);
        self.0.iter().rev().skip(1).fold(first, |all, nine| all + &format!("{nine:09}"))
    }
    fn ten_to(zeros: usize) -> Whole {
        Whole::read(&format!("1{}", "0".repeat(zeros)))
    }
    fn trimmed(mut self) -> Whole {
        while self.0.last() == Some(&0) {
            self.0.pop();
        }
        self
    }
    fn is_zero(&self) -> bool {
        self.0.is_empty()
    }
    /// The same as a number the processor knows, where it is short enough.
    fn short(&self) -> Option<u128> {
        (self.0.len() <= 4).then(|| self.0.iter().rev().fold(0, |n, nine| n * u128::from(NINE) + u128::from(*nine)))
    }
    fn of(mut short: u128) -> Whole {
        let mut out = Vec::new();
        while short > 0 {
            out.push((short % u128::from(NINE)) as u32);
            short /= u128::from(NINE);
        }
        Whole(out)
    }
    fn against(&self, other: &Whole) -> Ordering {
        self.0.len().cmp(&other.0.len()).then_with(|| self.0.iter().rev().cmp(other.0.iter().rev()))
    }
    fn plus(&self, other: &Whole) -> Whole {
        let (mut out, mut carried) = (Vec::new(), 0);
        for at in 0..self.0.len().max(other.0.len()) {
            let sum = self.0.get(at).copied().unwrap_or(0) + other.0.get(at).copied().unwrap_or(0) + carried;
            out.push(sum % NINE as u32);
            carried = sum / NINE as u32;
        }
        out.push(carried);
        Whole(out).trimmed()
    }
    /// Less the other, which is no larger.
    fn less(&self, other: &Whole) -> Whole {
        let (mut out, mut owed) = (Vec::new(), 0);
        for (at, nine) in self.0.iter().enumerate() {
            let take = other.0.get(at).copied().unwrap_or(0) + owed;
            owed = u32::from(*nine < take);
            out.push(nine + owed * NINE as u32 - take);
        }
        Whole(out).trimmed()
    }
    fn times(&self, other: &Whole) -> Whole {
        let mut out = vec![0u64; self.0.len() + other.0.len() + 1];
        for (at, a) in self.0.iter().enumerate() {
            let mut carried = 0;
            for (on, b) in other.0.iter().enumerate() {
                let sum = out[at + on] + u64::from(*a) * u64::from(*b) + carried;
                out[at + on] = sum % NINE;
                carried = sum / NINE;
            }
            out[at + other.0.len()] += carried;
        }
        Whole(out.into_iter().map(|nine| nine as u32).collect()).trimmed()
    }
    /// How often the other goes into it, and what is left.
    fn by(&self, other: &Whole) -> (Whole, Whole) {
        if let (Some(a), Some(b)) = (self.short(), other.short()) {
            return (Whole::of(a / b), Whole::of(a % b));
        }
        let (mut out, mut left) = (vec![0; self.0.len()], Whole::default());
        for at in (0..self.0.len()).rev() {
            left.0.insert(0, self.0[at]);
            left = left.trimmed();
            // The largest that still goes into what is left: thirty looks, for a thousand million of them.
            let (mut fits, mut above) = (0, NINE as u32);
            while above - fits > 1 {
                let middle = fits + (above - fits) / 2;
                if other.times(&Whole(vec![middle])).against(&left) == Ordering::Greater { above = middle } else { fits = middle }
            }
            left = left.less(&other.times(&Whole(vec![fits]).trimmed()));
            out[at] = fits;
        }
        (Whole(out).trimmed(), left)
    }
    /// The largest number that goes into both.
    fn shared(&self, other: &Whole) -> Whole {
        let (mut a, mut b) = (self.clone(), other.clone());
        while !b.is_zero() {
            let left = a.by(&b).1;
            a = std::mem::replace(&mut b, left);
        }
        a
    }
}

/// A fraction in its lowest terms.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Exact {
    minus: bool,
    over: Whole,
    under: Whole,
}

impl Exact {
    fn new(minus: bool, over: Whole, under: Whole) -> Result<Exact, Wrong> {
        if under.is_zero() {
            return Err(Wrong::ByZero);
        }
        if over.0.len() + under.0.len() > LONGEST {
            return Err(Wrong::TooLong);
        }
        let shared = over.shared(&under);
        Ok(Exact { minus: minus && !over.is_zero(), over: over.by(&shared).0, under: under.by(&shared).0 })
    }
    /// "12.50", "-0.5", "12." and what `write` wrote: "-1/3".
    pub fn read(text: &str) -> Option<Exact> {
        let (minus, text) = text.strip_prefix('-').map_or((false, text), |rest| (true, rest));
        let (over, under) = match text.split_once('/') {
            Some((over, under)) => (over.to_string(), under.to_string()),
            None => {
                let (whole, part) = text.split_once('.').unwrap_or((text, ""));
                (format!("{whole}{part}"), format!("1{}", "0".repeat(part.len())))
            }
        };
        let digits = |text: &str| !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
        (digits(&over) && digits(&under)).then(|| Exact::new(minus, Whole::read(&over), Whole::read(&under)).ok()).flatten()
    }
    /// All of it, to go on with.
    pub fn write(&self) -> String {
        format!("{}{}/{}", if self.minus { "-" } else { "" }, self.over.write(), self.under.write())
    }
    pub fn plus(&self, other: &Exact) -> Result<Exact, Wrong> {
        let (a, b, under) = (self.over.times(&other.under), other.over.times(&self.under), self.under.times(&other.under));
        if self.minus == other.minus {
            return Exact::new(self.minus, a.plus(&b), under);
        }
        match a.against(&b) {
            Ordering::Less => Exact::new(other.minus, b.less(&a), under),
            _ => Exact::new(self.minus, a.less(&b), under),
        }
    }
    pub fn less(&self, other: &Exact) -> Result<Exact, Wrong> {
        self.plus(&other.turned())
    }
    pub fn times(&self, other: &Exact) -> Result<Exact, Wrong> {
        Exact::new(self.minus != other.minus, self.over.times(&other.over), self.under.times(&other.under))
    }
    pub fn by(&self, other: &Exact) -> Result<Exact, Wrong> {
        Exact::new(self.minus != other.minus, self.over.times(&other.under), self.under.times(&other.over))
    }
    pub fn turned(&self) -> Exact {
        Exact { minus: !self.minus && !self.over.is_zero(), ..self.clone() }
    }
    /// As a decimal number of at most so many digits, and whether that is all of it: ("0.333333", false). A number
    /// too large or too small to be written out has the place of its point behind it: "1.5e40".
    pub fn shown(&self, digits: usize) -> (String, bool) {
        if self.over.is_zero() {
            return ("0".into(), true);
        }
        // How many places its first digit is before the point (0: units, -1: tenths).
        let mut place = self.over.write().len() as i64 - self.under.write().len() as i64;
        let tens = |n: i64| Whole::ten_to(n.max(0) as usize);
        if self.over.times(&tens(-place)).against(&self.under.times(&tens(place))) == Ordering::Less {
            place -= 1;
        }
        // So many digits of it as one whole number, and the last of them rounded.
        let moved = digits as i64 - 1 - place;
        let under = self.under.times(&tens(-moved));
        let (mut all, left) = self.over.times(&tens(moved)).by(&under);
        if left.plus(&left).against(&under) != Ordering::Less {
            all = all.plus(&Whole(vec![1]));
        }
        let mut text = all.write();
        if text.len() > digits {
            place += 1;
        }
        text.truncate(text.trim_end_matches('0').len());
        let written = if (0..digits as i64).contains(&place) {
            let before = place as usize + 1;
            if text.len() <= before { format!("{text:0<before$}") } else { format!("{}.{}", &text[..before], &text[before..]) }
        } else if (-7..0).contains(&place) {
            format!("0.{}{text}", "0".repeat((-place - 1) as usize))
        } else {
            format!("{}{}{}e{place}", &text[..1], if text.len() > 1 { "." } else { "" }, &text[1..])
        };
        (format!("{}{written}", if self.minus { "-" } else { "" }), left.is_zero())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn n(text: &str) -> Exact {
        Exact::read(text).unwrap()
    }
    fn is(what: Result<Exact, Wrong>, text: &str) {
        assert_eq!(what.unwrap().shown(18), (text.to_string(), true));
    }

    #[test]
    fn nothing_is_lost() {
        is(n("0.1").plus(&n("0.2")), "0.3");
        is(n("1").by(&n("3")).unwrap().times(&n("3")), "1");
        is(n("123456789").times(&n("987654321")), "121932631112635269");
        is(n("5").less(&n("7.25")), "-2.25");
        is(n("-0.5").times(&n("-0.5")), "0.25");
        is(n("1").by(&n("8")), "0.125");
        assert_eq!(n("4").by(&n("0")), Err(Wrong::ByZero));
        assert_eq!(Exact::read(&n("1").by(&n("-3")).unwrap().write()), Some(n("-1").by(&n("3")).unwrap()));
    }

    /// Long numbers, worked with nine digits at a time, against what the processor says of short ones and against
    /// each other: what is taken apart is put together again.
    #[test]
    fn long_numbers_come_apart_and_together() {
        let mut seed = 7u64;
        let mut next = |most: u64| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (seed >> 33) % most
        };
        for _ in 0..400 {
            let (long, short) = (3 + next(70) as usize, 1 + next(50) as usize);
            let mut digits = |many: usize| (0..many).map(|_| char::from(b'0' + next(10) as u8)).collect::<String>();
            let (a, b) = (Whole::read(&digits(long)), Whole::read(&format!("7{}", digits(short))));
            let (often, left) = a.by(&b);
            assert_eq!(often.times(&b).plus(&left), a);
            assert_eq!(left.against(&b), Ordering::Less);
            assert_eq!(a.plus(&b).less(&b), a);
        }
    }

    #[test]
    fn what_is_shown_is_rounded_once_and_says_so() {
        let third = n("1").by(&n("3")).unwrap();
        assert_eq!(third.shown(6), ("0.333333".into(), false));
        assert_eq!(n("2").by(&n("3")).unwrap().shown(6), ("0.666667".into(), false));
        assert_eq!(n("999999.6").shown(6), ("1e6".into(), false));
        assert_eq!(n("1200").shown(6), ("1200".into(), true));
        assert_eq!(n("0.00012").shown(6), ("0.00012".into(), true));
        assert_eq!(n("0.000000012").shown(6), ("1.2e-8".into(), true));
        assert_eq!(n("15000000000000000000000000").shown(18), ("1.5e25".into(), true));
        assert_eq!(n("-0").shown(6), ("0".into(), true));
    }

    #[test]
    fn what_never_ends_growing_is_stopped() {
        let mut it = n("7");
        let stopped = (0..40).find_map(|_| match it.times(&it) {
            Ok(more) => { it = more; None }
            Err(why) => Some(why),
        });
        assert_eq!(stopped, Some(Wrong::TooLong));
    }
}

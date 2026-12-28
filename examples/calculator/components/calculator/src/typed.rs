//! What somebody has typed so far, one part after the other: numbers as they are being typed ("12.", "-0.5"), signs
//! ("+", "(", "²"), and "=" with a fraction behind it for a result that goes on being worked with ("=1/3").
use crate::exact::{Exact, Wrong};

pub const PLUS: &str = "+";
pub const MINUS: &str = "−";
pub const TIMES: &str = "×";
pub const OVER: &str = "÷";
const SIGNS: [&str; 4] = [PLUS, MINUS, TIMES, OVER];
/// What is put behind a value and changes it: a hundredth, its square, its cube, one divided by it.
const AFTER: [&str; 4] = ["%", "²", "³", "⁻¹"];
/// As many digits as somebody can type into one number, and parts into one sum.
const DIGITS: usize = 30;
const PARTS: usize = 200;

pub type Typed = Vec<String>;

fn is_sign(part: &str) -> bool {
    SIGNS.contains(&part)
}
/// A number, or what is a value by now.
fn is_value(part: &str) -> bool {
    part == ")" || AFTER.contains(&part) || is_number(part)
}
fn is_number(part: &str) -> bool {
    part.starts_with('=') || part.bytes().any(|b| b.is_ascii_digit())
}
fn open(typed: &Typed) -> usize {
    typed.iter().filter(|p| *p == "(").count() - typed.iter().filter(|p| *p == ")").count()
}

/// One key is pressed. (What "=" does is `finish`.)
pub fn press(typed: &mut Typed, key: &str) {
    let last = typed.last().cloned().unwrap_or_default();
    let push = |typed: &mut Typed, part: &str| {
        if typed.len() < PARTS {
            typed.push(part.to_string());
        }
    };
    // A number that is over: "12." is 12.
    let over = |typed: &mut Typed| {
        if let Some(number) = typed.last_mut().filter(|part| part.ends_with('.')) {
            number.pop();
        }
    };
    match key {
        "C" => typed.clear(),
        "⌫" => match typed.last_mut() {
            Some(number) if is_number(number) && !number.starts_with('=') => {
                number.pop();
                if number.is_empty() {
                    typed.pop();
                }
            }
            _ => drop(typed.pop()),
        },
        "±" => match typed.last_mut() {
            Some(number) if is_number(number) => {
                let (begins, rest) = if number.starts_with('=') { number.split_at(1) } else { ("", number.as_str()) };
                *number = match rest.strip_prefix('-') {
                    Some(rest) => format!("{begins}{rest}"),
                    None => format!("{begins}-{rest}"),
                };
            }
            Some(minus) if *minus == "-" => drop(typed.pop()),
            Some(value) if is_value(value) => {}
            _ => push(typed, "-"),
        },
        "." | "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" => {
            // A result makes room for the next number, unless something is being done with it.
            if last.starts_with('=') {
                typed.pop();
            } else if is_value(&last) && !is_number(&last) {
                push(typed, TIMES);
            }
            if !typed.last().is_some_and(|part| part == "-" || is_number(part)) {
                push(typed, "");
            }
            let Some(number) = typed.last_mut() else { return };
            let digits = number.trim_start_matches('-');
            if (key == "." && number.contains('.')) || digits.bytes().filter(u8::is_ascii_digit).count() >= DIGITS {
                return;
            }
            if digits == "0" && key != "." {
                number.pop();
            } else if digits.is_empty() && key == "." {
                number.push('0');
            }
            number.push_str(key);
        }
        "(" => {
            if last != "-" {
                if is_value(&last) {
                    over(typed);
                    push(typed, TIMES);
                }
                push(typed, "(");
            }
        }
        ")" => {
            if open(typed) > 0 && is_value(&last) {
                over(typed);
                push(typed, ")");
            }
        }
        sign if is_sign(sign) => {
            if last == "-" {
                typed.pop();
            }
            match typed.last().map(String::as_str) {
                // A minus where a number is to come belongs to the number.
                None | Some("(") if sign == MINUS => push(typed, "-"),
                Some(TIMES | OVER) if sign == MINUS && last != "-" => push(typed, "-"),
                None => typed.extend(["0".to_string(), sign.to_string()]),
                Some("(") => {}
                Some(before) if is_sign(before) => *typed.last_mut().unwrap() = sign.to_string(),
                _ => {
                    over(typed);
                    push(typed, sign);
                }
            }
        }
        after if AFTER.contains(&after) && is_value(&last) => {
            over(typed);
            push(typed, after);
        }
        _ => {}
    }
}

/// A result from before is wanted here: in the place of the number that is being typed, if one is.
pub fn put(typed: &mut Typed, result: &str) {
    match typed.last() {
        Some(last) if is_number(last) || last == "-" => drop(typed.pop()),
        Some(last) if is_value(last) => typed.push(TIMES.to_string()),
        _ => {}
    }
    typed.push(format!("={result}"));
}

/// As much of it as is a sum already, with nothing left open.
pub fn whole(typed: &Typed) -> Typed {
    let mut typed = typed.clone();
    while typed.last().is_some_and(|part| !is_value(part)) {
        typed.pop();
    }
    if let Some(number) = typed.last_mut().filter(|part| part.ends_with('.')) {
        number.pop();
    }
    typed.extend(std::iter::repeat_n(")".to_string(), open(&typed)));
    typed
}

/// What it comes to. None: nothing is to be worked out yet, a number is just a number.
pub fn result(typed: &Typed) -> Option<Result<Exact, Wrong>> {
    let typed = whole(typed);
    (typed.len() > 1).then(|| Sum { parts: &typed, at: 0 }.sum())
}

struct Sum<'a> {
    parts: &'a [String],
    at: usize,
}

impl Sum<'_> {
    fn next(&self) -> &str {
        self.parts.get(self.at).map_or("", String::as_str)
    }
    /// × and ÷ go before + and −.
    fn sum(&mut self) -> Result<Exact, Wrong> {
        let mut all = self.product()?.0;
        while let sign @ (PLUS | MINUS) = self.next() {
            let adds = sign == PLUS;
            self.at += 1;
            let (mut more, share) = self.product()?;
            // "200 + 10 %" is ten percent of the 200 more.
            if share {
                more = more.times(&all)?;
            }
            all = if adds { all.plus(&more)? } else { all.less(&more)? };
        }
        Ok(all)
    }
    /// And whether it is a percentage and nothing else.
    fn product(&mut self) -> Result<(Exact, bool), Wrong> {
        let (mut all, mut share) = self.value()?;
        while let sign @ (TIMES | OVER) = self.next() {
            let times = sign == TIMES;
            self.at += 1;
            let more = self.value()?.0;
            all = if times { all.times(&more)? } else { all.by(&more)? };
            share = false;
        }
        Ok((all, share))
    }
    fn value(&mut self) -> Result<(Exact, bool), Wrong> {
        let number = |text: &str| Exact::read(text).expect("a number is one");
        let part = self.next().to_string();
        self.at += 1;
        let (mut value, mut share) = if part == "(" {
            let inside = self.sum()?;
            self.at += 1;
            (inside, false)
        } else {
            (number(part.trim_start_matches('=')), false)
        };
        while AFTER.contains(&self.next()) {
            share = self.next() == "%";
            value = match self.next() {
                "%" => value.by(&number("100"))?,
                "²" => value.times(&value)?,
                "³" => value.times(&value)?.times(&value)?,
                _ => number("1").by(&value)?,
            };
            self.at += 1;
        }
        Ok((value, share))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn typed(keys: &str) -> Typed {
        let mut typed = Typed::new();
        for key in keys.split_whitespace() {
            press(&mut typed, key);
        }
        typed
    }
    fn comes_to(keys: &str, shows: &str) {
        let said = result(&typed(keys)).map(|out| out.map(|it| it.shown(18).0));
        assert_eq!(said, Some(Ok(shows.to_string())), "{keys}: {:?}", typed(keys));
    }

    #[test]
    fn what_people_expect_of_a_calculator() {
        comes_to("0 . 1 + 0 . 2", "0.3");
        comes_to("2 + 3 × 4", "14");
        comes_to("( 2 + 3 ) × 4", "20");
        comes_to("( 2 + 3", "5");
        comes_to("2 ( 3 + 1 )", "8");
        comes_to("2 0 0 + 1 0 %", "220");
        comes_to("2 0 0 − 1 0 %", "180");
        comes_to("2 0 0 × 1 0 %", "20");
        comes_to("5 × − 3", "-15");
        comes_to("− 3 ²", "9");
        comes_to("4 ⁻¹ + 1", "1.25");
        comes_to("1 ÷ 3 × 3", "1");
        comes_to("1 2 + 3 ×", "15");
        comes_to("5 ± + 2", "-3");
        assert_eq!(result(&typed("4 ÷ 0")), Some(Err(Wrong::ByZero)));
        assert_eq!(result(&typed("1 2 . 5")), None);
    }

    #[test]
    fn keys_that_do_not_fit_leave_what_is_typed_whole() {
        assert_eq!(typed("0 0 5"), ["5"]);
        assert_eq!(typed(". 5 . 5"), ["0.55"]);
        assert_eq!(typed("5 + × ÷"), ["5", OVER]);
        assert_eq!(typed("5 × − +"), ["5", PLUS]);
        assert_eq!(typed("1 2 . +"), ["12", PLUS]);
        assert_eq!(typed("× 3"), ["0", TIMES, "3"]);
        assert_eq!(typed("1 2 + ⌫ ⌫"), ["1"]);
        assert_eq!(typed(") % ⌫"), Typed::new());
        assert_eq!(typed("± 5 ±"), ["5"]);
        assert_eq!(typed("( − 5 )"), ["(", "-5", ")"]);
    }

    #[test]
    fn a_result_goes_on_or_makes_room() {
        let go = |keys: &str| {
            let mut typed = Typed::from(["=1/3".to_string()]);
            keys.split_whitespace().for_each(|key| press(&mut typed, key));
            typed
        };
        assert_eq!(go("7"), ["7"]);
        assert_eq!(go("× 3"), ["=1/3", TIMES, "3"]);
        assert_eq!(go("±"), ["=-1/3"]);
        assert_eq!(result(&go("× 3")).unwrap().unwrap().shown(18), ("1".into(), true));
        let mut from_before = typed("5 + 2");
        put(&mut from_before, "1/3");
        assert_eq!(from_before, ["5", PLUS, "=1/3"]);
    }

    /// Whatever is pressed in whatever order: it is a sum that comes to something, or to nothing yet, and never one
    /// that cannot be read.
    #[test]
    fn no_order_of_keys_breaks_it() {
        let keys = ["0", "1", "7", ".", "+", MINUS, TIMES, OVER, "%", "²", "⁻¹", "±", "(", ")", "⌫", "3", "C"];
        let mut seed = 11u64;
        for _ in 0..3_000 {
            let mut typed = Typed::new();
            for _ in 0..24 {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                press(&mut typed, keys[(seed >> 33) as usize % keys.len()]);
                let _ = result(&typed);
            }
        }
    }
}

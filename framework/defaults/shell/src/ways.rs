//! What a panel shows, on its way to whoever draws it. Every name in it is looked at, and what is between two changes is copied as it is: a tree of
//! all its values, or even each value written anew, would be most of what a screen costs.
use crate::leads;
use appd::{parse, refuse, Entry, Error, Result, Unread, Value};
use std::{borrow::Cow, ops::Range};

/// Makes every way to a screen in it an address, and leaves out what leads nowhere: a link or a scan that only goes there is left out whole, and
/// so is a block that is only a button (`"role": "button"`), or its `fallback` is there instead; anything else (a card, a banner) stays without
/// its way there.
pub fn led(blocks: Box<Unread>, screens: &[Entry]) -> Result<Box<Unread>> {
    let mut walk = Walk { text: blocks.get(), at: 0, out: String::new(), copied: 0, deep: 0, screens };
    walk.value()?;
    if walk.copied == 0 {
        return Ok(blocks);
    }
    walk.copy(walk.text.len());
    Unread::from_string(walk.out).map_err(|e| Error::new(e.to_string()))
}

/// Goes through a text that is known to be JSON.
struct Walk<'a> {
    text: &'a str,
    at: usize,
    /// What it becomes, as far as the text is `copied` or left out.
    out: String,
    copied: usize,
    /// In how many lists and objects it is.
    deep: usize,
    screens: &'a [Entry],
}

/// What is to be known of a value for what it is in.
#[derive(Default)]
struct Seen {
    /// It is a way, and leads nowhere.
    nowhere: bool,
    /// A list goes without it.
    away: bool,
    /// It is only a button, and leads nowhere: a list has this of it instead (where that is in `out`), or nothing.
    instead: Option<Option<(Range<usize>, Box<Seen>)>>,
}

impl<'a> Walk<'a> {
    fn here(&self) -> u8 {
        self.text.as_bytes()[self.at]
    }
    #[inline(always)]
    fn space(&mut self) {
        while self.here() <= b' ' {
            self.at += 1;
        }
    }
    /// Copies what comes before this place, as far as that is not done.
    fn copy(&mut self, to: usize) {
        self.out.push_str(&self.text[self.copied..to]);
        self.copied = to;
    }
    /// Puts this where the text from there up to here was.
    fn put(&mut self, from: usize, instead: &str) {
        self.copy(from);
        self.out.push_str(instead);
        self.copied = self.at;
    }

    /// Goes past a string, which is what is between its quotes.
    fn string(&mut self) -> Cow<'a, str> {
        let from = self.at;
        let mut plain = true;
        self.at += 1;
        while self.here() != b'"' {
            if self.here() == b'\\' {
                plain = false;
                self.at += 1;
            }
            self.at += 1;
        }
        self.at += 1;
        // (A name may be written as "\u0074o", and is "to" to everybody who reads it.)
        if plain { self.text[from + 1..self.at - 1].into() } else { appd::text(&parse(&self.text[from..self.at])).into() }
    }
    /// Goes past any value, whatever is in it.
    fn past(&mut self) -> &'a str {
        let from = self.at;
        let mut open = 0;
        loop {
            match self.here() {
                b'"' => _ = self.string(),
                b'{' | b'[' => (open, self.at) = (open + 1, self.at + 1),
                b'}' | b']' => (open, self.at) = (open - 1, self.at + 1),
                b',' | b':' | b' ' | b'\n' | b'\r' | b'\t' => self.at += 1,
                _ => while self.text.as_bytes().get(self.at).is_some_and(|b| !matches!(b, b',' | b'}' | b']' | b' ' | b'\n' | b'\r' | b'\t')) {
                    self.at += 1;
                },
            }
            if open == 0 {
                return &self.text[from..self.at];
            }
        }
    }
    /// Goes through what is in a list or an object. What is not to stay goes, and one of the commas around it.
    fn each(&mut self, mut stays: impl FnMut(&mut Self) -> Result<bool>) -> Result<()> {
        self.deep += 1;
        if self.deep > 128 {
            return refuse(400, "too much inside of one another");
        }
        self.at += 1;
        let (mut from, mut first) = (self.at, true);
        loop {
            self.space();
            if let b'}' | b']' = self.here() {
                self.at += 1;
                self.deep -= 1;
                return Ok(());
            }
            let before = (self.out.len(), self.copied);
            let stays = stays(self)?;
            self.space();
            if !stays {
                if first && self.here() == b',' {
                    self.at += 1;
                }
                self.out.truncate(before.0);
                self.copied = before.1;
                self.put(from, "");
            }
            first &= !stays;
            from = self.at;
            if !first && self.here() == b',' {
                self.at += 1;
            }
        }
    }

    fn value(&mut self) -> Result<Seen> {
        match self.here() {
            b'{' => self.object(),
            b'[' => self.each(Self::block).map(|()| Seen::default()),
            _ => {
                self.past();
                Ok(Seen::default())
            }
        }
    }
    /// One of a list.
    fn block(&mut self) -> Result<bool> {
        let (start, before) = (self.at, (self.out.len(), self.copied));
        let mut seen = self.value()?;
        while let Some(instead) = seen.instead.take() {
            let Some((of, next)) = instead else { return Ok(false) };
            let text = self.out[of.clone()].to_string();
            self.out.truncate(before.0);
            self.copied = before.1;
            self.put(start, &text);
            seen = *next;
            // What may be there instead of that has moved with it.
            if let Some(Some((inner, _))) = &mut seen.instead {
                let moved = of.end - self.out.len();
                *inner = inner.start - moved..inner.end - moved;
            }
        }
        Ok(!seen.away)
    }
    fn object(&mut self) -> Result<Seen> {
        let (mut nowhere, mut only_goes, mut dead, mut button, mut away) = (false, true, false, false, false);
        let (mut method, mut path, mut own, mut fallback) = (false, false, Vec::new(), None);
        self.each(|walk| {
            let name = walk.string();
            walk.space();
            walk.at += 1;
            walk.space();
            let from = walk.at;
            only_goes &= name == "label" || name == "to" || name == "go";
            match &*name {
                "to" | "go" if walk.here() == b'{' || (name == "to" && walk.here() == b'"') => {
                    let to: Value = parse(walk.past());
                    match leads(&to, walk.screens) {
                        Some(address) => {
                            only_goes = false;
                            walk.put(from, &Value::from(address).to_string());
                        }
                        // (A button that leads nowhere once it is done is still a button.)
                        None => {
                            nowhere |= name == "to";
                            return Ok(false);
                        }
                    }
                }
                "to" | "go" => {
                    only_goes = false;
                    walk.value()?;
                }
                // What it puts on the screen and what is there at first are its component's, and a "to" in them is no way to a screen.
                "put" | "values" => _ = walk.past(),
                // So is what a button sends, and where outside it takes somebody. Only at the end is it known whether this is one.
                "body" | "visit" => {
                    walk.copy(from);
                    let start = walk.out.len();
                    walk.value()?;
                    walk.copy(walk.at);
                    own.push((start..walk.out.len(), &walk.text[from..walk.at]));
                }
                "fallback" => {
                    walk.copy(from);
                    let start = walk.out.len();
                    let seen = walk.value()?;
                    walk.copy(walk.at);
                    fallback = (&walk.text[from..walk.at] != "null").then(|| (start..walk.out.len(), Box::new(seen)));
                }
                "role" if walk.here() == b'"' => button = walk.string() == "button",
                _ => {
                    let seen = walk.value()?;
                    match &*name {
                        "press" => dead = seen.nowhere,
                        "link" | "scan" => away |= seen.nowhere,
                        "method" => method = true,
                        "path" => path = true,
                        _ => {}
                    }
                }
            }
            Ok(true)
        })?;
        for (led, said) in own.into_iter().rev().filter(|_| method && path) {
            if let Some((of, _)) = fallback.as_mut().filter(|(of, _)| of.start >= led.end) {
                *of = of.start - led.len() + said.len()..of.end - led.len() + said.len();
            }
            self.out.replace_range(led, said);
        }
        Ok(Seen { nowhere, away: away || (nowhere && only_goes), instead: (dead && button).then_some(fallback) })
    }
}

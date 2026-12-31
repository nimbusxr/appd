//! What somebody typed behind `appd`.
use crate::ask::Done;
use std::collections::HashMap;

/// Every command, and what each takes: also what somebody is shown.
const USAGE: &str = include_str!("usage.txt");

/// What is behind an option.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Behind { Nothing, Value, Perhaps }

/// What a command takes, as its line in the usage text says: nothing else is taken, so that nobody believes that it did something.
#[derive(Debug)]
struct Takes<'a> {
    /// Each option: its name, how it is written, and what is behind it.
    options: Vec<(&'a str, &'a str, Behind)>,
    /// How many words that are no options. None: as many as somebody likes.
    words: Option<usize>,
}
impl Takes<'_> {
    fn of(form: &str) -> Takes<'_> {
        // (Of "--node <device's key>)" the end is the first of these that is not within <...>.)
        let end = |at: usize| { let mut within = false; form[at..].find(|c| { if c == '<' { within = true } else if c == '>' { within = false } !within && [' ', ']', ')'].contains(&c) }).map_or(form.len(), |n| at + n) };
        let options = form.match_indices("--").filter(|(at, _)| form[..*at].ends_with([' ', '[', '('])).map(|(at, _)| {
            let named = end(at);
            let behind = if form[named..].starts_with(" <") { Behind::Value } else if form[named..].starts_with(" (<") { Behind::Perhaps } else { Behind::Nothing };
            (&form[at + 2..named], &form[at..if behind == Behind::Value { end(named + 1) } else { named }], behind)
        }).collect();
        let words: Vec<usize> = form.match_indices('<').map(|(at, _)| at).filter(|at| {
            let before = form[..*at].trim_end_matches('(').trim_end();
            !form[..*at].ends_with('=') && !before.rsplit(' ').next().is_some_and(|last| last.trim_start_matches(['[', '(']).starts_with("--"))
        }).collect();
        let many = words.iter().any(|at| form[*at..end(*at)].ends_with("..."));
        Takes { options, words: (!many).then_some(words.len()) }
    }
}

pub struct Args {
    pub command: String,
    pub rest: Vec<String>,
    flags: HashMap<String, Option<String>>,
    /// Each `--team <name>=<key>`.
    pub teams: Vec<(String, String)>,
}
impl Args {
    pub fn read(all: impl IntoIterator<Item = String>) -> Done<Args> {
        let mut all = all.into_iter().peekable();
        let mut args = Args { command: all.next().unwrap_or_default(), rest: vec![], flags: HashMap::new(), teams: vec![] };
        let form = form(&args.command);
        if form.is_empty() { return Err(format!("there is no command \"{}\". There are {}", args.command, listed(&commands())).into()); }
        let takes = Takes::of(&form);
        while let Some(one) = all.next() {
            // (What is one letter behind a dash is meant as an option as well, and there is none like that.)
            let short = one.len() == 2 && one.starts_with('-') && one.as_bytes()[1].is_ascii_alphabetic();
            let Some(name) = one.strip_prefix("--").filter(|name| !name.is_empty()).or(short.then_some("")) else { args.rest.push(one); continue };
            let Some((name, written, behind)) = takes.options.iter().find(|it| it.0 == name) else {
                let there = if takes.options.is_empty() { "no options".into() } else { listed(&takes.options.iter().map(|it| it.1).collect::<Vec<_>>()) };
                return Err(format!("appd {} has no {one}: it takes {there}", args.command).into());
            };
            let value = all.next_if(|next| *behind != Behind::Nothing && !next.starts_with("--"));
            if *behind == Behind::Value && value.is_none() { return Err(format!("something is missing behind {one}: {written}").into()); }
            if *name == "team" { let (team, key) = value.as_deref().and_then(|it| it.split_once('=')).ok_or_else(|| written.to_string())?; args.teams.push((team.into(), key.into())); } else { args.flags.insert(name.to_string(), value); }
        }
        // (Said without them: one of them may be a secret.)
        if takes.words.is_some_and(|most| args.rest.len() > most) { return Err(format!("that is more than appd {} takes: {form}", args.command).into()); }
        Ok(args)
    }
    pub fn is(&self, name: &str) -> bool { self.flags.contains_key(name) }
    pub fn flag(&self, name: &str) -> Option<&str> { self.flags.get(name)?.as_deref() }
    /// The words behind the command that are no options: what this one is for is said where it is missing.
    pub fn word(&self, no: usize) -> Done<&str> {
        self.rest.get(no).map(String::as_str).ok_or_else(|| format!("something is missing: {}", form(&self.command)).into())
    }
    pub fn number(&self, name: &str) -> Done<Option<f64>> {
        self.flag(name).map(|said| said.parse().map_err(|_| format!("--{name} is followed by a number, and \"{said}\" is none").into())).transpose()
    }
    /// Several, with commas between them.
    pub fn list(&self, name: &str) -> Vec<String> {
        self.flag(name).unwrap_or("").split(',').filter(|it| !it.is_empty()).map(String::from).collect()
    }
}

/// Several, as one says them.
fn listed(all: &[&str]) -> String {
    match all { [] => String::new(), [one] => one.to_string(), [most @ .., last] => format!("{} and {last}", most.join(", ")) }
}
fn commands() -> Vec<&'static str> {
    USAGE.lines().filter_map(|line| line.strip_prefix("  ")?.split(' ').next()).filter(|it| !it.is_empty()).collect()
}
pub fn usage() -> String { USAGE.trim_end().replace("{url}", &crate::ask::url()) }
/// What there is to say of one command. Nothing: there is no such command.
pub fn about(command: &str) -> Option<String> {
    // (What goes on in the next line is further in: its first word there is empty.)
    if command.is_empty() { return None; }
    let mut lines = USAGE.lines().skip_while(|line| line.strip_prefix("  ").and_then(|it| it.split(' ').next()) != Some(command));
    let first = lines.next()?;
    let more = lines.take_while(|line| line.starts_with("   "));
    Some(std::iter::once(first).chain(more).collect::<Vec<_>>().join("\n"))
}
/// How it is written.
fn form(command: &str) -> String {
    about(command).map_or(String::new(), |it| format!("appd {}", it.lines().next().unwrap_or("").trim_start().split("   ").next().unwrap_or("")))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn read(all: &str) -> Done<Args> { Args::read(all.split(' ').map(String::from)) }

    #[test]
    fn options_and_words_may_stand_in_any_order() {
        let it = read("install library --percent 5 main --force loans@1.0.0 --subjects a,b").unwrap();
        assert_eq!((it.command.as_str(), it.rest.join(" ").as_str(), it.is("force"), it.flag("percent"), it.list("subjects").len()), ("install", "library main loans@1.0.0", true, Some("5"), 2));
        assert_eq!(read("trust library --key k.json --team x=y=z").unwrap().teams, [("x".to_string(), "y=z".to_string())]);
        let it = read("claims library --again --component loans").unwrap();
        assert!(it.is("again") && it.flag("again").is_none() && it.flag("component") == Some("loans"));
        assert_eq!(read("claims library --again c1").unwrap().flag("again"), Some("c1"));
    }
    #[test]
    fn what_nobody_knows_is_said() {
        let said = |all: &str| read(all).err().unwrap().message;
        assert_eq!(said("serve --thread 1"), "appd serve has no --thread: it takes --port <n>, --fresh, --data <dir>, --no-publish, --secrets <file>, --authority <file> and --threads <n>");
        assert_eq!(said("status library --json"), "appd status has no --json: it takes no options");
        // One that another command has is none of this one's.
        assert_eq!(said("remove library main loans --stop books"), "appd remove has no --stop: it takes --force and --json");
        assert!(said("serve -p 8977").starts_with("appd serve has no -p: it takes --port <n>"));
        assert!(said("aply library.yaml").starts_with("there is no command \"aply\". There are dev, serve, build, "));
        for all in ["serve --data", "serve --data --fresh"] { assert_eq!(said(all), "something is missing behind --data: --data <dir>"); }
        assert!(read("status").unwrap().word(0).err().unwrap().message.starts_with("something is missing: appd status <app>"));
    }
    #[test]
    fn no_word_is_left_out_of_account() {
        assert_eq!(read("status library main").err().unwrap().message, "that is more than appd status takes: appd status <app>");
        // What was one value to somebody, and two words to their shell.
        let said = read("secret payments open sesame").err().unwrap().message;
        assert!(said.starts_with("that is more than appd secret takes") && !said.contains("sesame"));
        assert_eq!(read("secret payments -x9").unwrap().rest, ["payments", "-x9"]);
        assert_eq!(read("build a b c d e f").unwrap().rest.len(), 6);
    }
    #[test]
    fn each_command_takes_what_its_line_says() {
        let words = |command: &str| Takes::of(&form(command)).words;
        for (command, most) in [("dev", Some(1)), ("serve", None), ("publish", None), ("trust", Some(1)), ("artifacts", Some(0)), ("asked", Some(1)), ("enrol", Some(2)), ("secret", Some(2)), ("operator", Some(2)), ("operators", Some(0)), ("let-in", Some(2)), ("claims", Some(1)), ("settle", Some(2)), ("withdraw", Some(1)), ("install", Some(3)), ("variant", Some(5)), ("embeds", Some(2)), ("carry", Some(2)), ("wiring", Some(3))] { assert_eq!(words(command), most, "{command}"); }
        let behind = |command: &str, name: &str| Takes::of(&form(command)).options.iter().find(|it| it.0 == name).map(|it| (it.1.to_string(), it.2));
        assert_eq!(behind("trust", "team"), Some(("--team <name>=<key file or public key>".into(), Behind::Value)));
        assert_eq!(behind("claims", "again"), Some(("--again".into(), Behind::Perhaps)));
        assert_eq!(behind("claims", "component"), Some(("--component <[scope/]name>".into(), Behind::Value)));
        assert_eq!(behind("withdraw", "node"), Some(("--node <device's key>".into(), Behind::Value)));
        assert_eq!((behind("secret", "back"), behind("secret", "from")), (Some(("--back".into(), Behind::Nothing)), Some(("--from <file>".into(), Behind::Value))));
        assert_eq!(behind("operator", "key"), Some(("--key <public key or key file>".into(), Behind::Value)));
        assert_eq!(behind("wiring", "waiting"), Some(("--waiting".into(), Behind::Nothing)));
        assert_eq!(commands().len(), USAGE.lines().filter(|line| line.starts_with("  ") && !line.starts_with("   ")).count());
    }
    #[test]
    fn a_command_says_what_it_is_for() {
        assert!(about("dev").unwrap().starts_with("  dev [<composition.yaml>]") && !about("dev").unwrap().contains("  serve ["));
        assert!(about("nothing").is_none() && about("").is_none());
    }
}

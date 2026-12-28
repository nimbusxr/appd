//! Composition files: what an application is made of, as somebody writes it.
use crate::ask::Done;
use crate::json::{map, say, Json};
use serde_saphyr::{NonFiniteFloatPolicy, UserMessageFormatter};
use std::fs;
use std::path::Path;

/// What is written in YAML, as JSON: by YAML 1.2, in which `yes` is a word and `012` is twelve, and with `<<: *name`, which takes over what was given a name, as
/// Docker Compose has it.
fn yaml(text: &str) -> Done<Json> {
    let how = serde_saphyr::options! {
        strict_booleans: true, allow_numeric_underscores: false, reject_unsupported_tags: true, with_snippet: false,
        non_finite_float_policy: NonFiniteFloatPolicy::Reject,
    };
    serde_saphyr::from_str_with_options(text, how).map_err(|e| e.render_with_formatter(&UserMessageFormatter).into())
}

/// Reads one. YAML may use the short form: `components: { catalog: 1.0.0 }` means the artifact catalog@1.0.0. What is to be
/// under `/.well-known/` it names as files, from where it is itself; here is what is in them.
pub fn read(file: &str) -> Done<Json> {
    let text = fs::read_to_string(file).map_err(|e| e.to_string())?;
    let is_json = file.ends_with(".json");
    let mut doc = if is_json { Json::read(&text)? } else { yaml(&text)? };
    if !matches!(doc, Json::Map(_)) { return Err("it says nothing of an application".into()); }
    let beside = |path: &Json| { let at = Path::new(file).parent().unwrap_or(Path::new("")).join(path.said()); fs::read_to_string(&at).map_err(|e| format!("{}: {e}", at.display())) };
    let well_known = match doc.at("wellKnown") {
        Json::Map(all) => Some(Json::Map(all.iter().map(|(name, it)| Ok((name.clone(), if it.at("file").is_null() { beside(it)?.into() } else { map([("text", say(beside(it.at("file"))?)), ("root", Some(it.at("root").clone()).filter(|it| !it.is_null()))]) }))).collect::<Done<_>>()?)),
        _ => None,
    };
    if is_json {
        if let Some(it) = well_known { doc.put("wellKnown", it); }
        return Ok(doc);
    }
    let mut scopes = [doc.take("compositions"), doc.take("scopes")].into_iter().find(|it| !it.is_null()).unwrap_or_else(|| map([("main", Some(map([("components", Some(match doc.take("components") { Json::Null => Json::Map(vec![]), it => it }))])))]));
    if let Json::Map(scopes) = &mut scopes {
        for (_, scope) in scopes {
            let Json::Map(all) = scope else { continue };
            for (_, components) in all.iter_mut().filter(|(name, _)| name == "components") {
                let Json::Map(components) = components else { continue };
                for (name, one) in components {
                    let version = match one { Json::Text(it) if !it.contains('@') => it.clone(), Json::Number(it) => return Err(format!("the version of {name} is written with three numbers: {name}: {it}.0").into()), _ => continue };
                    *one = format!("{name}@{version}").into();
                }
            }
        }
    }
    let some = |it: Json| Some(it).filter(|it| !it.is_null());
    Ok(map([("application", some(doc.take("application"))), ("scopes", Some(scopes)), ("follows", some(doc.take("follows"))), ("wellKnown", well_known)]))
}
/// Which application a file is for, and what it says of it. `called`: it is to be called something else.
pub fn said_in(file: &str, called: Option<&str>) -> Done<(String, Json)> {
    let mut doc = read(file).map_err(|e| format!("{file}: {}", e.message))?;
    let name = doc.take("application");
    let name = called.or(name.text().filter(|it| !it.is_empty())).ok_or_else(|| format!("{file} does not say which application it is for: `application: <name>`"))?.to_string();
    Ok((name, doc))
}
/// The one in this folder, where there is one and no more.
pub fn here() -> Done<String> {
    let mut names: Vec<String> = fs::read_dir(".").into_iter().flatten().flatten().map(|it| it.file_name().to_string_lossy().to_string()).filter(|name| !name.starts_with('.') && [".yaml", ".yml", ".json"].iter().any(|end| name.ends_with(end))).collect();
    names.sort();
    let (mut all, mut unread) = (vec![], vec!["there is no composition in this folder: a YAML file that says `application: <name>`".to_string()]);
    for file in names {
        match read(&file) { Ok(doc) if !doc.at("application").is_null() => all.push(file), Ok(_) => {} Err(e) => unread.push(format!("{file} could not be read: {}", e.message)) }
    }
    if all.len() > 1 { return Err(format!("which composition: {}?", all.join(", ")).into()); }
    all.pop().ok_or_else(|| unread.join("\n").into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_short_form_is_written_out() {
        let at = std::env::temp_dir().join(format!("appd-composition-{}", std::process::id()));
        fs::create_dir_all(&at).unwrap();
        let file = at.join("library.yaml").display().to_string();
        fs::write(at.join("security.txt"), "Contact: us\n").unwrap();
        fs::write(&file, "application: library\ncomponents:\n  loans: 1.0.0\n  desk: { artifact: shell@1.0.0 }\n  lent: loans@2.0.0\nwellKnown:\n  security.txt: security.txt\n  other: { file: security.txt, root: true }\n").unwrap();
        assert_eq!(read(&file).unwrap().to_string(), r#"{"application":"library","scopes":{"main":{"components":{"loans":"loans@1.0.0","desk":{"artifact":"shell@1.0.0"},"lent":"loans@2.0.0"}}},"wellKnown":{"security.txt":"Contact: us\n","other":{"text":"Contact: us\n","root":true}}}"#);
        assert_eq!(said_in(&file, Some("other")).unwrap().0, "other");
        fs::write(&file, "components: {}\n").unwrap();
        assert_eq!(said_in(&file, None).unwrap_err().message, format!("{file} does not say which application it is for: `application: <name>`"));
        fs::remove_dir_all(&at).unwrap();
    }

    fn reads(it: &str, json: &str) { assert_eq!(yaml(it).map(|it| it.to_string()).map_err(|e| e.message), Ok(json.to_string()), "{it}"); }
    fn refuses(it: &str, why: &str) { let said = yaml(it).unwrap_err().message; assert!(said.contains(why), "{it}\n{said}"); }

    #[test]
    fn a_composition() {
        reads("# A library.\napplication: library\ncomponents:\n  desk: { artifact: shell@1.0.0, web: pages@1.0.0 }  # the shell\n  loans: 1.0.0\n",
            r#"{"application":"library","components":{"desk":{"artifact":"shell@1.0.0","web":"pages@1.0.0"},"loans":"1.0.0"}}"#);
        reads("a:\n  b:\n    - x\n    - y: 1\n      z: [1, two, 3.5]\n  c:\n  - level\n  - as far out\nd:\n", r#"{"a":{"b":["x",{"y":1,"z":[1,"two",3.5]}],"c":["level","as far out"]},"d":null}"#);
        reads("limits: { steps: 20000, memory: 256 }\nurl: http://127.0.0.1:18081/a#b\nof: { to: http://x.y:1/, \"a.*\": b }\n", r#"{"limits":{"steps":20000,"memory":256},"url":"http://127.0.0.1:18081/a#b","of":{"to":"http://x.y:1/","a.*":"b"}}"#);
        reads("- - 1\n  - 2\n-\n  a: 1\n- # nothing\n- b\n", r#"[[1,2],{"a":1},null,"b"]"#);
        reads("", "null");
        reads("---\na: 1\n...\n", r#"{"a":1}"#);
    }
    #[test]
    fn what_was_given_a_name_is_said_again() {
        reads("one: &x { tcp: [\"a:1\", \"b:2\"] }\ntwo: &all\n  k: *x\nthree: *all\nfour: { x: *x, y: &y 5, z: *y }\n", r#"{"one":{"tcp":["a:1","b:2"]},"two":{"k":{"tcp":["a:1","b:2"]}},"three":{"k":{"tcp":["a:1","b:2"]}},"four":{"x":{"tcp":["a:1","b:2"]},"y":5,"z":5}}"#);
        reads("one: &x { a: 1, b: 2 }\ntwo:\n  <<: *x\n  b: 3\n", r#"{"one":{"a":1,"b":2},"two":{"b":3,"a":1}}"#);
        refuses("a: *b\n", "reference to unknown value at line 1");
    }
    #[test]
    fn text_in_every_form() {
        reads("a: it's a plain: one\n".replace(": one", " one").as_str(), r#"{"a":"it's a plain one"}"#);
        reads("a: 'it''s'\nb: \"tab\\t\\u00e9 \\ud83d\\ude00\"\nc: goes on\n  here\n\n  and there\nd: 1\n", r#"{"a":"it's","b":"tab\té 😀","c":"goes on here\nand there","d":1}"#);
        reads("a: |\n  one\n    two\n\n  three\nb: >-\n  one\n  two\n\n  three\nc: |+\n  x\n\nd: >\n  a\n    b\n  c\n", r#"{"a":"one\n  two\n\nthree\n","b":"one two\nthree","c":"x\n\n","d":"a\n  b\nc\n"}"#);
        reads("a: \"one\n  two\n\n  three \\\n  four\"\n", r#"{"a":"one two\nthree four"}"#);
        reads("a: [one\n  two, {b: c,\n d}]\n", r#"{"a":["one two",{"b":"c","d":null}]}"#);
    }
    #[test]
    fn what_words_stand_for() {
        reads("[~, null, true, False, 1, -2, +3, 0x1f, 0o17, 1.5, .5, 1e3, 1.0, 1.0.0, 012, yes, no, 1_000, 0x, \"1\", '']", r#"[null,null,true,false,1,-2,3,31,15,1.5,0.5,1000,1,"1.0.0",12,"yes","no","1_000","0x","1",""]"#);
        reads("1: a\n\"2\": b\ntrue: c\n", r#"{"1":"a","2":"b","true":"c"}"#);
    }
    #[test]
    fn what_is_wrong_is_refused_with_the_line_it_is_in() {
        refuses("a: 1\n b: 2\n", "at line 2");
        refuses("a:\n  b: 1\n c: 2\n", "at line 3");
        refuses("a: b: c\n", "at line 1");
        refuses("a: 1\na: 2\n", "duplicate mapping key `a` is not allowed here at line 2");
        refuses("a:\n\tb: 1\n", "tabs disallowed within this context (block indentation) at line 2");
        refuses("a: !secret 1\n", "unsupported tag `!secret` at line 1");
        refuses("a: 1\nb: [1, 2\n", "unclosed bracket '[' at line 2");
        refuses("a: \"x\n", "unclosed quote at line 1");
        refuses("a: 1\n---\nb: 2\n", "only single YAML document expected but multiple found at line 3");
        refuses("a: 1\nb\n", "at line 2");
        refuses("a: \"x\" y\n", "at line 1");
        refuses("a: - b\n", "at line 1");
        refuses("a: .inf\n", "is not a finite number at line 1");
        refuses("[1, 2]: b\n", "at line 1");
    }
    #[test]
    fn a_file_that_is_made_to_grow_is_refused() {
        // Each says the one before it nine times: 9^9 words, of 500 bytes.
        let words: String = (0..=9).map(|i| format!("a{i}: &a{i} [{}]\n", vec![if i == 0 { "x".into() } else { format!("*a{}", i - 1) }; 9].join(", "))).collect();
        refuses(&words, "too large or too complex");
        // One long text, said again and again.
        refuses(&format!("a: &a {}\nb: [{}]\n", "x".repeat(1 << 20), vec!["*a"; 5000].join(", ")), "too large or too complex");
        refuses(&"[".repeat(100_000), "recursion limit");
        refuses(&(0..1000).map(|i| format!("{}a:\n", " ".repeat(i))).collect::<String>(), "too large or too complex");
        refuses("a: &a [*a]\n", "Recursive reference");
    }
}

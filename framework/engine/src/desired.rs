//! The declarative layer: a desired composition, and the reconciliation that moves the running
//! registry toward it using only the rules of the calculus (paper, Section 5.2.1).
//!
//! A composition is a set of scopes. A scope is a realm: capability names, routes and entity
//! kinds are resolved inside it unless it explicitly imports a capability from another scope.
//! Reconciliation is level-triggered: edits change `state.desired`, and `enabled_steps` reports
//! whatever the rules allow next. Nothing here remembers how the composition was reached.
use crate::calculus::{self as calc, FiberSpec};
use crate::semver::{parse_version, satisfies, valid_range};
use crate::types::*;
use crate::views::Keyed;
use serde::{Deserialize, Serialize};
use serde_json::{json, Map};
use std::collections::{BTreeMap, BTreeSet};
use ts_rs::TS;

/// Canonical JSON: object keys in sorted order, no whitespace.
pub fn stable(value: &Json) -> String {
    match value {
        Json::Array(items) => format!("[{}]", items.iter().map(stable).collect::<Vec<_>>().join(",")),
        Json::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            format!("{{{}}}", keys.iter().map(|k| format!("{}:{}", Json::String((*k).clone()), stable(&map[*k]))).collect::<Vec<_>>().join(","))
        }
        other => other.to_string(),
    }
}

/// A component or scope name: lowercase letters, digits, dots and dashes.
pub fn valid_name(name: &str) -> bool {
    let mut bytes = name.bytes();
    let first_ok = bytes.next().is_some_and(|b| b.is_ascii_lowercase() || b.is_ascii_digit());
    first_ok && bytes.all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'.' || b == b'-')
}

#[derive(Clone, Debug)]
pub struct EffectiveEntry {
    /// "scope/name", or "scope/name~variant" for a variant.
    pub entry: String,
    /// The component this is, or is a variant of: "scope/name".
    pub family: String,
    pub scope: String,
    pub name: String,
    /// For a variant: its own artifact, configuration and audience, and no variants.
    pub spec: EntrySpec,
    pub requires: Vec<Requirement>,
    pub provides: Vec<Provision>,
    /// The keys of the conditions that must hold each time it is used: its team's, and those
    /// the composition adds.
    pub when: Vec<String>,
    /// Everything a revision can change. A fiber whose signature differs must be replaced.
    pub signature: String,
    /// Where its component is embedded. A variant is embedded where its component is.
    pub embed: Embedding,
    /// The systems outside that devices may ask by themselves, and which devices.
    pub outside: BTreeMap<String, Allow>,
}

/// Whether a component is copied to devices, and what must hold for one to be given it. The
/// conditions are capability keys.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Embedding {
    /// What it comes to. None: it runs at the origin only.
    pub does: Option<Allow>,
    /// What its team says: all of it that every version running here has in common.
    pub may: Option<Allow>,
    /// Why the first is less than the second: "composition", "secret" or "key".
    pub held: Option<&'static str>,
    /// Where it is embedded all the same, although keys are named in its configuration.
    pub keyed: Option<Keyed>,
}

/// The scopes a scope inherits from, most distant ancestor first, itself last.
fn chain(desired: &Desired, scope: &str) -> Res<Vec<String>> {
    let mut out: Vec<String> = Vec::new();
    let mut at = Some(scope.to_string());
    while let Some(s) = at {
        let Some(spec) = desired.scopes.get(&s) else { return fail("NO_SCOPE", format!("scope \"{s}\" is not defined")) };
        if out.contains(&s) {
            return fail("EXTENDS_CYCLE", format!("scope \"{scope}\" inherits from itself"));
        }
        at = spec.extends.clone();
        out.insert(0, s);
    }
    Ok(out)
}

/// capability -> the scope it is imported from, after inheritance.
fn imports_of(desired: &Desired, scope: &str) -> Res<BTreeMap<String, String>> {
    let mut out = BTreeMap::new();
    for s in chain(desired, scope)? {
        for (from, capabilities) in &desired.scopes[&s].imports {
            for c in capabilities {
                out.insert(c.clone(), from.clone());
            }
        }
    }
    Ok(out)
}

/// The realm a capability name is resolved in when named from `scope`.
pub fn realm_of(desired: &Desired, scope: &str, capability: &str) -> Res<String> {
    let mut seen: Vec<String> = Vec::new();
    let mut at = scope.to_string();
    loop {
        if seen.contains(&at) {
            return fail("IMPORT_CYCLE", format!("capability \"{capability}\" is imported in a cycle through {}", seen.join(" -> ")));
        }
        let Some(from) = imports_of(desired, &at)?.remove(capability) else { return Ok(at) };
        seen.push(at);
        at = from;
    }
}

/// The realm a capability is resolved in when it is named by a component that `f` installs: what the scope's table said when
/// `f`, or whoever installed that, was made, which is part of what it is (`effective_entries`). The composition may say
/// something else by now. Then all of them are about to go; or it says the first again before that, and all of them stay.
pub fn realm_under(state: &State, f: &Fiber, capability: &str) -> String {
    let mut root = f;
    while let Some(parent) = root.parent.as_ref().and_then(|p| state.fibers.get(p)) {
        root = parent;
    }
    let made: Json = serde_json::from_str(&root.spec).unwrap_or_default();
    made["realms"][capability].as_str().unwrap_or(&root.scope).to_string()
}

/// Every entry the composition asks for, after inheritance, keyed by "scope/name". A variant is
/// an entry of its own beside the component it varies, "scope/name~variant".
pub fn effective_entries(desired: &Desired) -> Res<Entries> {
    let mut out = BTreeMap::new();
    for (scope, spec) in &desired.scopes {
        if spec.is_abstract {
            continue;
        }
        let mut components: BTreeMap<&String, &EntrySpec> = BTreeMap::new();
        for s in chain(desired, scope)? {
            components.extend(desired.scopes[&s].components.iter());
        }
        // The scope's realm table is part of every fiber's identity, not only the realms of the keys
        // that fiber names itself: a fiber may instantiate children, which resolve their own
        // requirements through the same table. A realm that turns is an interface that changed, and
        // so a revision (paper, Section 4.4, Isolation).
        let mut realms = BTreeMap::new();
        for capability in imports_of(desired, scope)?.keys() {
            realms.insert(capability.clone(), realm_of(desired, scope, capability)?);
        }
        for (name, entry) in components {
            let family = format!("{scope}/{name}");
            let base = EntrySpec { variants: BTreeMap::new(), ..entry.clone() };
            let embed = embedding(scope, name, entry, &|c| realm_of(desired, scope, c))?;
            let variants = entry.variants.iter().map(|(variant, v)| {
                let spec = EntrySpec { artifact: v.artifact.clone(), manifest: v.manifest.clone(), config: v.config.clone(), audience: Some(v.audience.clone()), variants: BTreeMap::new(), when: entry.when.clone(), embed: entry.embed.clone(), limits: entry.limits, web: entry.web.clone() };
                (format!("{name}~{variant}"), spec)
            });
            for (name, spec) in std::iter::once((name.clone(), base)).chain(variants) {
                // A variant is installed under its component's name: both are "notes".
                let calc::Described { requires, provides, when } = calc::describe(scope, &family[scope.len() + 1..], &spec.manifest, &spec.when, &|c| realm_of(desired, scope, c))?;
                let keys: Vec<&String> = provides.iter().map(|p| &p.key).collect();
                // The audience is left out on purpose: who a fiber is offered to can change without
                // the fiber changing.
                let mut identity = json!({ "digest": spec.artifact.digest, "config": spec.config, "realms": realms, "provides": keys });
                // What the composition adds to what must hold is what the fiber asks for.
                if !spec.when.is_empty() {
                    identity["when"] = json!(when);
                }
                let signature = stable(&identity);
                let id = format!("{scope}/{name}");
                let outside = asked_by_devices(scope, &family[scope.len() + 1..], &spec, &|c| realm_of(desired, scope, c))?;
                out.insert(id.clone(), EffectiveEntry { entry: id, family: family.clone(), scope: scope.clone(), name, spec, requires, provides, when, signature, embed: embed.clone(), outside });
            }
        }
    }
    Ok(out)
}

fn describe_key(p: &Provision) -> String {
    match p.kind {
        Kind::Cap => format!("capability \"{}\"", p.name),
        Kind::Route => format!("route {}", p.name),
        Kind::Entity => format!("entity kind \"{}\"", p.name),
        Kind::Sequence => format!("the numbers \"{}\"", p.name),
        Kind::Claim => p.name.clone(),
    }
}

fn manifests(entry: &EntrySpec) -> impl Iterator<Item = &Manifest> {
    std::iter::once(&entry.manifest).chain(entry.variants.values().map(|v| &v.manifest))
}

/// Whether an entry is embedded. A device is given its code if every version of it that runs
/// here says it may be, and every condition any of them names holds, and every condition the
/// composition adds. The composition can only take away: `false`, or more conditions. And a
/// component whose configuration names a secret is embedded on no device: a secret is resolved
/// at the origin and never leaves it. Where it names them only for systems outside, it may run on a machine that was enrolled
/// to ask each of these, with a key that was given to that machine and not by the origin ([`Keyed`]).
fn embedding(scope: &str, name: &str, entry: &EntrySpec, realm_of: &dyn Fn(&str) -> Res<String>) -> Res<Embedding> {
    let mut keys: Vec<String> = Vec::new();
    for m in manifests(entry) {
        let Some(when) = m.embed.as_ref().and_then(Allow::conditions) else { return Ok(Embedding::default()) };
        for condition in when {
            keys.push(calc::condition_key(scope, name, m, condition, realm_of)?);
        }
    }
    let may = Some(Allow::of(keys.clone()));
    if configs(entry).any(names_a_secret_inside) {
        return Ok(Embedding { may, held: Some("secret"), ..Default::default() });
    }
    // (One that was applied before anybody looked for this, or whose new version may be embedded and whose last one might not.)
    if configs(entry).any(|config| typed_key(config).is_some()) {
        return Ok(Embedding { may, held: Some("key"), ..Default::default() });
    }
    let does = match &entry.embed {
        None => may.clone(),
        Some(said) => match said.conditions() {
            None => None,
            Some(more) => {
                for condition in more {
                    keys.push(calc::condition_key(scope, name, &entry.manifest, condition, realm_of)?);
                }
                Some(Allow::of(keys))
            }
        },
    };
    let systems = || configs(entry).filter_map(|config| config["outside"].as_object()).flatten().filter(|(_, to)| names_a_secret(to));
    if systems().next().is_some() {
        // (Only the origin connects to what does not speak HTTP.)
        let elsewhere = does.filter(|_| systems().all(|(_, to)| to["tcp"].is_null()));
        let keyed = elsewhere.map(|embed| Keyed { embed, systems: systems().map(|(system, _)| system.clone()).collect::<BTreeSet<_>>().into_iter().collect() });
        return Ok(Embedding { may, held: Some("secret"), keyed, ..Default::default() });
    }
    let held = (does != may).then_some("composition");
    Ok(Embedding { does, may, held, keyed: None })
}

/// The configurations of a component and of its variants.
fn configs(entry: &EntrySpec) -> impl Iterator<Item = &Json> {
    std::iter::once(&entry.config).chain(entry.variants.values().map(|v| &v.config))
}

/// Of the systems outside that a component asks, those that devices may ask by themselves, each with the conditions that must hold for one.
/// (What is wrong with how a composition says that is refused when it is applied. Where it was not, no device is told of it.)
fn asked_by_devices(scope: &str, name: &str, spec: &EntrySpec, realm_of: &dyn Fn(&str) -> Res<String>) -> Res<BTreeMap<String, Allow>> {
    let mut out = BTreeMap::new();
    for (system, to) in spec.config["outside"].as_object().into_iter().flatten() {
        let Ok(Some(allow)) = off_origin(to) else { continue };
        let keys = allow.conditions().unwrap_or_default().iter().map(|condition| calc::condition_key(scope, name, &spec.manifest, condition, realm_of)).collect::<Res<_>>()?;
        out.insert(system.clone(), Allow::of(keys));
    }
    Ok(out)
}

/// Which devices may ask a system outside by themselves, as its composition says it: `embed` of a system is written as that of a component is.
/// Devices are told where it is then, which may be somewhere else for them than for the origin: `{ "url": "http://printer.local", "when": [...] }`.
/// None: the origin asks it, or a machine that the operator enrolled to. An error: it says something there that no device may be told, or that makes no sense.
pub fn off_origin(to: &Json) -> Result<Option<Allow>, String> {
    let said = match &to["embed"] {
        Json::Null | Json::Bool(false) => return Ok(None),
        Json::Object(map) if map.contains_key("url") => {
            let conditions: serde_json::Map<String, Json> = map.iter().filter(|(name, _)| *name != "url").map(|(name, said)| (name.clone(), said.clone())).collect();
            if conditions.is_empty() { Allow::Plain(true) } else { Allow::read(&Json::Object(conditions))? }
        }
        said => Allow::read(said)?,
    };
    if ["key", "password", "certificate"].into_iter().any(|what| !to[what].is_null()) || names_a_secret(to) {
        return Err("devices would be given its key, and no key goes to one: the origin asks it, or a server that was given a key of its own".into());
    }
    if !to["tcp"].is_null() {
        return Err("only the origin connects to a system that does not speak HTTP".into());
    }
    if to["auth"] == "signed" {
        return Err("only the origin signs what it asks".into());
    }
    if to["tls"] == "own" {
        return Err("no device knows the authorities of your own: the origin asks it, or a server that has them".into());
    }
    if !to["embed"]["url"].is_string() && !to["url"].is_string() {
        return Err("devices are not told where it is: say \"url\"".into());
    }
    match typed_key(to) {
        Some(at) => Err(format!("\"{at}\" looks like a key, and no key goes to a device")),
        None => Ok(Some(said)),
    }
}

/// How two copies of one key of a record that is settled by merge come together.
pub const MERGES: [&str; 6] = ["counter", "fields", "last", "most", "least", "union"];

/// Does a configuration name a secret anywhere in it? A secret is written `{ "$secret": "name" }`
/// and is replaced by its value where the component runs at the origin.
pub fn names_a_secret(config: &Json) -> bool {
    match config {
        Json::Object(map) => map.contains_key("$secret") || map.values().any(names_a_secret),
        Json::Array(items) => items.iter().any(names_a_secret),
        _ => false,
    }
}

/// The same, but for what it says of the systems outside: that never leaves the origin, and whoever is to ask one elsewhere has a key of its own.
fn names_a_secret_inside(config: &Json) -> bool {
    match config {
        Json::Object(map) => map.contains_key("$secret") || map.iter().any(|(name, value)| name != "outside" && names_a_secret(value)),
        other => names_a_secret(other),
    }
}

/// Where a configuration has something in it that looks like a key, written out: "maps.apiKey". Such a component is on no device, for its
/// configuration goes wherever it does. It goes by the names keys are given, and by what the best known begin with. What anybody may see
/// says so in its name: "publicKey", "publishableKey". `outside` is left out: no device is sent that (`structure` in framework/core/src/nodes.rs).
pub fn typed_key(config: &Json) -> Option<String> {
    fn within(at: &str, name: &str, value: &Json) -> Option<String> {
        match value {
            // (The name of a secret is none.)
            Json::Object(map) if map.contains_key("$secret") => None,
            Json::Object(map) => map.iter().find_map(|(key, value)| within(&if at.is_empty() { key.clone() } else { format!("{at}.{key}") }, key, value)),
            Json::Array(items) => items.iter().enumerate().find_map(|(n, item)| within(&format!("{at}[{n}]"), name, item)),
            Json::String(text) if looks_like_a_key(name, text) => Some(at.to_string()),
            _ => None,
        }
    }
    let map = config.as_object()?;
    map.iter().filter(|(name, _)| *name != "outside").find_map(|(name, value)| within(name, name, value))
}
/// Does this begin as the best known secret keys do? Then it is one, whatever it is called.
pub fn begins_like_a_key(value: &str) -> bool {
    const BEGIN: [&str; 14] = ["sk_live_", "sk_test_", "rk_live_", "rk_test_", "whsec_", "sk-ant-", "sk-proj-", "ghp_", "gho_", "ghs_", "github_pat_", "glpat-", "xoxb-", "xoxp-"];
    value.contains("PRIVATE KEY-----") || BEGIN.iter().any(|begin| value.len() >= begin.len() + 8 && value.starts_with(begin))
}
fn looks_like_a_key(name: &str, value: &str) -> bool {
    const NAMES: [&str; 11] = ["apikey", "secretkey", "accesskey", "privatekey", "signingkey", "encryptionkey", "secret", "password", "token", "credential", "credentials"];
    if begins_like_a_key(value) {
        return true;
    }
    let name: String = name.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect();
    // (An address is none, nor is what a field is called: "token": "/token", "password": "Password".)
    let made_up = value.len() >= 8 && (value.len() >= 16 || value.contains(|c: char| c.is_ascii_digit())) && !value.contains(char::is_whitespace) && !value.starts_with('/') && !value.contains("://");
    made_up && !name.contains("public") && !name.contains("publishable") && NAMES.iter().any(|end| name.ends_with(end))
}

/// A composition is valid when its entries' exclusive claims are pairwise disjoint. This is the
/// conflict policy: a second claimant of a capability, route or entity kind is rejected, whole.
/// The answer is what it comes to.
pub fn validate(desired: &Desired, state: &State) -> Res<Entries> {
    let said = desired.follows.unwrap_or_default();
    if let Some(said) = [said.each, said.all].into_iter().flatten().find(|said| !(1..=Follows::MOST).contains(said)) {
        return fail("BAD_LIMITS", format!("{said} answers that go on cannot be what may be open at once: from 1 to {}", Follows::MOST));
    }
    for (scope, spec) in &desired.scopes {
        if !valid_name(scope) {
            return fail("BAD_NAME", format!("\"{scope}\" is not a valid scope name"));
        }
        chain(desired, scope)?;
        for from in spec.imports.keys() {
            match desired.scopes.get(from) {
                None => return fail("NO_SCOPE", format!("scope \"{scope}\" imports from undefined scope \"{from}\"")),
                Some(other) if other.is_abstract => return fail("BAD_IMPORT", format!("scope \"{scope}\" imports from \"{from}\", which is a template and never runs")),
                Some(_) if from == scope => return fail("BAD_IMPORT", format!("scope \"{scope}\" imports from itself")),
                Some(_) => {}
            }
        }
        // A name means one thing in a scope. Of two places it was imported from, one would be
        // used and the other passed over, and nobody would be told which.
        let mut had: BTreeMap<&String, &String> = BTreeMap::new();
        for (from, capability) in spec.imports.iter().flat_map(|(from, all)| all.iter().map(move |c| (from, c))) {
            if let Some(other) = had.insert(capability, from).filter(|other| *other != from) {
                return fail("BAD_IMPORT", format!("scope \"{scope}\" imports \"{capability}\" from \"{other}\" and from \"{from}\": a name means one thing in a scope"));
            }
        }
        for (name, entry) in &spec.components {
            if !valid_name(name) {
                return fail("BAD_NAME", format!("\"{name}\" is not a valid component name"));
            }
            if let Some(variant) = entry.variants.keys().find(|v| !valid_name(v)) {
                return fail("BAD_NAME", format!("\"{variant}\" is not a valid variant name"));
            }
            let audiences = entry.audience.iter().chain(entry.variants.values().map(|v| &v.audience));
            if let Some(bad) = audiences.into_iter().find(|a| a.percent > 100) {
                return fail("BAD_AUDIENCE", format!("\"{name}\" cannot be offered to {} percent of subjects; a share is between 0 and 100", bad.percent));
            }
            for (what, said, most) in [("million steps", entry.limits.and_then(|l| l.steps), Limits::MOST_STEPS), ("MB of memory", entry.limits.and_then(|l| l.memory), Limits::MOST_MEMORY)] {
                if let Some(said) = said.filter(|said| !(1..=most).contains(said)) {
                    return fail("BAD_LIMITS", format!("\"{name}\" cannot be given {said} {what}: from 1 to {most}"));
                }
            }
            // Embedding: a composition holds a component back, and never says more than its team
            // did. What it asks for outright is refused where it cannot be had; what it leaves
            // to the team goes as far as the team says, and nowhere with a secret in its
            // configuration.
            if entry.embed.as_ref().is_some_and(|said| said.conditions().is_some()) {
                if let Some(m) = manifests(entry).find(|m| m.embed.as_ref().and_then(Allow::conditions).is_none()) {
                    return fail("UNEMBEDDABLE", format!("\"{name}\" is to be embedded, and {}@{} does not say it may be: its team says that, with \"embed\" in its manifest", m.name, m.version));
                }
                if configs(entry).any(names_a_secret_inside) {
                    return fail("SECRET_OFF_ORIGIN", format!("\"{name}\" is to be embedded, and its configuration names a secret: a secret is resolved at the origin and never leaves it"));
                }
            }
            for m in manifests(entry) {
                for (kind, e) in &m.entities {
                    // Whose a record is must be said where a copy is given to its owner, and
                    // nowhere else: there it would be read as meaning something.
                    if (e.copy == Some(Copying::Own(Own::Owner))) != e.owner.as_deref().is_some_and(|o| !o.is_empty()) {
                        return fail("BAD_MANIFEST", format!("{}@{}: \"{kind}\" names where its state says whose it is (\"owner\") exactly when a copy of it may be held by its \"owner\"", m.name, m.version));
                    }
                    if let Some((key, how)) = e.merge.iter().flatten().find(|(_, how)| !MERGES.contains(&how.as_str())) {
                        return fail("BAD_MANIFEST", format!("{}@{} says \"{key}\" of \"{kind}\" merges as \"{how}\"; it is one of: {}", m.name, m.version, MERGES.join(", ")));
                    }
                    // What is settled by merge is settled between nodes: they must hold it.
                    if e.merge.is_some() && e.copy.is_none() {
                        return fail("BAD_MANIFEST", format!("{}@{} says \"{kind}\" is settled by merge, and does not say who may hold a copy of it", m.name, m.version));
                    }
                    if e.merge.is_some() && e.after.is_some() {
                        return fail("BAD_MANIFEST", format!("{}@{} says what is run after \"{kind}\" was changed, and that it is settled by merge: each node changes its own copy of one, and no change is the last", m.name, m.version));
                    }
                    if e.merge.is_some() && e.keep.is_some() {
                        return fail("BAD_MANIFEST", format!("{}@{} says how long \"{kind}\" is kept, and that it is settled by merge: a node that is cut off may still be writing to its copy of one, so these stay", m.name, m.version));
                    }
                }
                for route in &m.routes {
                    if route.path.split('/').rev().skip(1).any(|part| part == "*") || (route.path.contains('*') && !crate::calculus::wild(&route.path)) {
                        return fail("BAD_MANIFEST", format!("{}@{} says {} {}: a \"*\" is the whole last part of a path, and stands for everything under what comes before it", m.name, m.version, route.method, route.path));
                    }
                    if route.offline.as_deref().is_some_and(|o| !["queue", "never"].contains(&o)) {
                        return fail("BAD_MANIFEST", format!("{}@{} says {} {} is \"{}\" offline; it is one of: queue, never", m.name, m.version, route.method, route.path, route.offline.as_deref().unwrap_or("")));
                    }
                    if route.presented.as_deref().is_some_and(|p| p != "offline") {
                        return fail("BAD_MANIFEST", format!("{}@{} says {} {} is done for someone who is there \"{}\"; the one word for that is: offline", m.name, m.version, route.method, route.path, route.presented.as_deref().unwrap_or("")));
                    }
                }
                for (capability, range) in m.requires.iter().chain(&m.optional) {
                    if !valid_range(range) {
                        return fail("BAD_MANIFEST", format!("{}@{} requires \"{capability}\" with an unreadable version range \"{range}\"", m.name, m.version));
                    }
                }
                if let Some(capability) = m.optional.keys().find(|c| m.requires.contains_key(*c) || m.provides.contains_key(*c)) {
                    return fail("BAD_MANIFEST", format!("{}@{} says \"{capability}\" is optional, and that it requires or provides it", m.name, m.version));
                }
                for (capability, p) in &m.provides {
                    if parse_version(&p.version).is_none() {
                        return fail("BAD_MANIFEST", format!("{}@{} provides \"{capability}\" with an unreadable version \"{}\"", m.name, m.version, p.version));
                    }
                    for (op, operation) in &p.operations {
                        if let Some((field, to)) = operation.refers.iter().find(|(_, to)| !p.operations.contains_key(*to)) {
                            return fail("BAD_MANIFEST", format!("{}@{} says \"{field}\" of a {op} of \"{capability}\" names a {to}, and \"{capability}\" has no operation \"{to}\"", m.name, m.version));
                        }
                    }
                }
                // Confinement: a component claims entries only of capabilities it declared.
                if let Some(capability) = m.claims.keys().find(|c| ![&m.requires, &m.optional].iter().any(|all| all.contains_key(*c)) && !m.provides.contains_key(*c)) {
                    return fail("BAD_MANIFEST", format!("{}@{} claims entries of \"{capability}\", which it neither requires nor provides", m.name, m.version));
                }
            }
        }
    }
    let entries = effective_entries(desired)?;
    not_circular(&entries)?;
    let split = split_among(&entries);
    // key -> who claims it: one entry, or several that are variants of one component.
    let mut claimed: BTreeMap<String, Vec<&EffectiveEntry>> = BTreeMap::new();
    for e in entries.values() {
        if split.contains(&e.family) {
            splittable(e)?;
        }
        for p in &e.provides {
            let holders = claimed.entry(p.key.clone()).or_default();
            for other in holders.iter() {
                if !calc::shared(p.kind, &other.entry, &e.entry) {
                    return Err(EngineError::with("CONFLICT", format!("{} and {} both claim {} in scope \"{}\"", e.entry, other.entry, describe_key(p), e.scope), json!({ "key": p.key, "entries": [other.entry, e.entry] })));
                }
                readable_both_ways(other, e, p)?;
            }
            holders.push(e);
        }
    }
    // Claims held by fibers that components instantiated themselves are not in `desired`.
    for f in state.fibers.values() {
        if f.parent.is_none() || f.retired {
            continue;
        }
        let root = calc::family_of(calc::root_of(&f.entry));
        if split.contains(&root) && f.provides.iter().any(|p| p.kind == Kind::Cap) {
            return fail("UNSPLITTABLE", format!("{} provides a capability, and was installed by \"{root}\": a component whose children provide capabilities cannot run for part of the traffic", f.entry));
        }
        for p in &f.provides {
            if let Some(other) = claimed.get(&p.key).into_iter().flatten().find(|other| !calc::shared(p.kind, &other.entry, &f.entry)) {
                return Err(EngineError::with("CONFLICT", format!("{} and {} both claim {} in scope \"{}\"", other.entry, f.entry, describe_key(p), f.scope), json!({ "key": p.key, "entries": [f.entry, other.entry] })));
            }
        }
    }
    Ok(entries)
}

/// Whether a condition holds is asked of a component. If that component needs, itself or
/// through what it uses, one that is only used while the condition holds, there is no answer
/// to begin with: that is refused, and not found out when someone is turned away.
fn not_circular(entries: &BTreeMap<String, EffectiveEntry>) -> Res<()> {
    let answering = |key: &str| entries.values().filter(|e| e.provides.iter().any(|p| p.kind == Kind::Cap && p.key == key)).collect::<Vec<_>>();
    let conditions: BTreeSet<&String> = entries.values().flat_map(|e| &e.when).collect();
    for key in conditions {
        let (mut seen, mut to_see) = (BTreeSet::new(), answering(key));
        while let Some(e) = to_see.pop() {
            if !seen.insert(&e.entry) {
                continue;
            }
            if e.when.contains(key) {
                let by = answering(key).first().map(|a| a.entry.clone()).unwrap_or_default();
                let through = if by == e.entry { String::new() } else { format!(", which needs {}", e.entry) };
                return fail("CONDITION_CYCLE", format!("whether \"{}\" holds is answered by {by}{through}, and {} is only used while it holds: nobody could ever say", calc::name_in(key), e.entry));
            }
            to_see.extend(e.requires.iter().flat_map(|r| answering(&r.key)));
        }
    }
    Ok(())
}

/// What will not work the way a composition reads, though nothing of it is refused.
///
/// A component that may go to a device needs what it needs there too, and it asks there whoever
/// added something to it that answers for itself: a rule, a panel. Where one of these stays
/// behind, the component goes without it for as long as the device is cut off, and whoever wrote
/// the composition hears of it now. A condition is no such need: a device that cannot ask goes by
/// the origin's last word on it.
pub fn warnings(state: &State) -> Res<Vec<String>> {
    let entries = effective_entries(&state.desired)?;
    let answering = |key: &str| entries.values().find(|e| e.provides.iter().any(|p| p.kind == Kind::Cap && p.key == key));
    let named = |keys: &[&String]| keys.iter().map(|key| format!("\"{}\"", calc::name_in(key))).collect::<Vec<_>>().join(" and ");
    // What must hold for `other` to be on a device, beyond `mine`. None: it is on no device at all.
    let beyond = |mine: &[String], other: &EffectiveEntry| -> Option<Vec<String>> {
        other.embed.does.as_ref().and_then(Allow::conditions).map(|theirs| theirs.iter().filter(|key| !mine.contains(key)).cloned().collect())
    };
    let mut out = Vec::new();
    for e in entries.values() {
        let of_kinds = e.provides.iter().flat_map(|p| p.begin.iter().chain(match &p.copy { Some(Copying::Allow(allow)) => Some(allow), _ => None }));
        let unanswered: BTreeSet<&String> = e.embed.does.iter().chain(of_kinds).filter_map(Allow::conditions).flatten().filter(|key| answering(key).is_none()).collect();
        for key in unanswered {
            out.push(format!("{}: nobody answers whether {} holds, so what it says goes to a device then goes to none", e.entry, named(&[key])));
        }
        let Some(mine) = e.embed.does.as_ref().and_then(Allow::conditions) else { continue };
        let mut without = Vec::new();
        for r in e.requires.iter().filter(|r| !e.when.contains(&r.key)) {
            let Some(from) = answering(&r.key) else { continue };
            match beyond(mine, from).as_deref() {
                None => without.push(format!("\"{}\" ({} stays at the origin)", r.name, from.entry)),
                Some([]) => {}
                Some(more) => without.push(format!("\"{}\" where {} does not hold ({})", r.name, named(&more.iter().collect::<Vec<_>>()), from.entry)),
            }
        }
        if !without.is_empty() {
            out.push(format!("{} may be on a device, and while that is offline it goes without {}", e.entry, without.join(", ")));
        }
        // Who added something to it and has to be asked for it. (What a component installed itself is on no device.)
        let mut unasked: BTreeMap<&str, BTreeSet<String>> = BTreeMap::new();
        for added in state.effects.iter().filter(|added| added.handler.is_some() && e.provides.iter().any(|p| p.kind == Kind::Cap && p.key == added.key)) {
            let Some(owner) = state.fibers.get(&added.fiber) else { continue };
            let what = match entries.get(&owner.entry).and_then(|owner| beyond(mine, owner)).as_deref() {
                None => added.op.clone(),
                Some([]) => continue,
                Some(more) => format!("{} where {} does not hold", added.op, named(&more.iter().collect::<Vec<_>>())),
            };
            unasked.entry(&owner.entry).or_default().insert(what);
        }
        if !unasked.is_empty() {
            let who: Vec<String> = unasked.iter().map(|(owner, what)| format!("{owner} ({})", what.iter().cloned().collect::<Vec<_>>().join(", "))).collect();
            let them = if who.len() == 1 { "that" } else { "these" };
            out.push(format!("{} may be on a device, and while that is offline it cannot ask {}: let {them} go there as well (\"embed\": true), or keep {} at the origin (embed: false)", e.entry, who.join(", "), e.entry));
        }
    }
    Ok(out)
}

/// The components that do not run the same way for every request: offered to an audience, or
/// running in more than one variant.
fn split_among(entries: &BTreeMap<String, EffectiveEntry>) -> BTreeSet<String> {
    entries.values().filter(|e| e.spec.audience.is_some() || e.entry != e.family).map(|e| e.family.clone()).collect()
}

pub fn split_families(desired: &Desired) -> Res<BTreeSet<String>> {
    Ok(split_among(&effective_entries(desired)?))
}

/// A capability is what other components commit to when they activate, once and for every
/// request alike. Its provider can therefore not differ from one request to the next.
fn splittable(e: &EffectiveEntry) -> Res<()> {
    match e.provides.iter().find(|p| p.kind == Kind::Cap) {
        Some(p) => {
            let (m, how) = (&e.spec.manifest, if e.entry == e.family { "be offered to an audience or have variants" } else { "be a variant" });
            fail("UNSPLITTABLE", format!("{}@{} provides capability \"{}\", which other components plug into; a component that provides a capability cannot {how}", m.name, m.version, p.name))
        }
        None => Ok(()),
    }
}

/// Variants of one component work on the same stored entities, in either order. Each must
/// therefore be able to read what the other writes.
fn readable_both_ways(a: &EffectiveEntry, b: &EffectiveEntry, p: &Provision) -> Res<()> {
    if p.kind != Kind::Entity {
        return Ok(());
    }
    let declared = |e: &EffectiveEntry| e.provides.iter().find(|x| x.key == p.key).map(|x| (x.schema.unwrap_or(1), x.reads.clone().unwrap_or_default()));
    let (Some((a_schema, a_reads)), Some((b_schema, b_reads))) = (declared(a), declared(b)) else { return Ok(()) };
    // A kind is settled by merge or by one authority, never both: two variants that disagreed
    // would each be undoing what the other took to be settled.
    let merges = |e: &EffectiveEntry| e.provides.iter().find(|x| x.key == p.key).and_then(|x| x.merge.clone());
    if merges(a) != merges(b) {
        let (x, y) = (&a.spec.manifest, &b.spec.manifest);
        return fail("UNSPLITTABLE", format!(
            "{}@{} and {}@{} do not say the same about how entity kind \"{}\" is settled when copies of it were written apart; as variants of \"{}\" both would be working on the same entities",
            x.name, x.version, y.name, y.version, p.name, a.family
        ));
    }
    for (writer, schema, reader, reads, own) in [(a, a_schema, b, &b_reads, b_schema), (b, b_schema, a, &a_reads, a_schema)] {
        if schema != own && !reads.contains(&schema) {
            let (w, r) = (&writer.spec.manifest, &reader.spec.manifest);
            return fail("UNSPLITTABLE", format!(
                "{}@{} stores entity kind \"{}\" at schema {schema}, which {}@{} does not declare it can read; as variants of \"{}\" both would be working on the same entities",
                w.name, w.version, p.name, r.name, r.version, a.family
            ));
        }
    }
    Ok(())
}

// ---------------------------------------------------------------- what is stored, and who can read it

/// What may be stored of a kind that a version which has it like this does not say it can read: the number of each such form, and
/// the last version that stored it so.
fn unread<'a>(state: &'a State, p: &'a Provision) -> impl Iterator<Item = (u32, &'a String)> {
    let forms = state.stored.iter().filter_map(|stored| stored.get(&p.key)).flatten();
    forms.filter(|(form, _)| **form != p.schema.unwrap_or(1) && !p.reads.iter().flatten().any(|reads| reads == *form)).map(|(form, by)| (*form, by))
}

/// That, for whoever released the version, and what to do about it.
fn cannot_read(version: &str, scope: &str, p: &Provision, forms: &[(u32, &String)]) -> String {
    let stored: Vec<String> = forms.iter().map(|(form, by)| format!("{form} (stored by {})", if *by == version { "an earlier build of it" } else { by.as_str() })).collect();
    let reads: BTreeSet<u32> = p.reads.iter().flatten().copied().chain(forms.iter().map(|(form, _)| *form)).collect();
    let reads: Vec<String> = reads.iter().map(u32::to_string).collect();
    format!("{version} cannot read every \"{}\" there is in scope \"{scope}\": some may still be at schema {}. Once its code can read these, say \"reads\": [{}] of \"{}\" in its manifest.", p.name, stored.join(" or "), reads.join(", "), p.name)
}

/// A record stays in the form it was stored in until somebody changes it. So a version has to read every form that its kinds were
/// ever stored in here, and not only what the one before it stores: one that does not say it can is refused. Where one that ran
/// already (`was`) could not either, nothing gets worse: that was done by force, and is not to be said again each time.
fn readable(state: &State, was: &Entries, is: &Entries) -> Res<()> {
    let mut refused = Vec::new();
    for e in is.values() {
        for p in &e.provides {
            let known: BTreeSet<u32> = was.values().flat_map(|e| &e.provides).filter(|other| other.key == p.key).flat_map(|other| unread(state, other)).map(|(form, _)| form).collect();
            let forms: Vec<_> = unread(state, p).filter(|(form, _)| !known.contains(form)).collect();
            if !forms.is_empty() {
                refused.push(cannot_read(&version_of(&e.spec.artifact), &e.scope, p, &forms));
            }
        }
    }
    if refused.is_empty() {
        return Ok(());
    }
    fail("UNREADABLE", format!("{} With --force it is done all the same: such a record then answers with an error, and all others work.", refused.join(" ")))
}

/// What runs here and cannot read all that may be stored: by force, or installed by another component, of which nobody knows before
/// it does so.
pub fn unreadable(state: &State) -> Vec<String> {
    let running = state.fibers.values().filter(|f| !f.retired);
    running.flat_map(|f| f.provides.iter().map(move |p| (f, p))).filter_map(|(f, p)| {
        let forms: Vec<_> = unread(state, p).collect();
        (!forms.is_empty()).then(|| format!("{} Until then such a record answers with an error, and all others work.", cannot_read(&version_of(&f.artifact), &f.scope, p, &forms)))
    }).collect()
}

// ---------------------------------------------------------------- what would stop

/// Some words after another, and how many more there are.
fn listed(all: &[String]) -> String {
    match all {
        [] => String::new(),
        [one] => one.clone(),
        [some @ .., last] if all.len() <= 3 => format!("{} and {last}", some.join(", ")),
        _ => format!("{} and {} more", all[..2].join(", "), all.len() - 2),
    }
}

/// What a component would not have of what it requires, for whoever would stop it. `among`: all there would be; `runs`: those of
/// them that would run.
fn lacks(one: &One, among: &[One], runs: &BTreeSet<&str>) -> Vec<String> {
    let offers = |r: &Requirement| among.iter().filter_map(|other| Some((other, other.offers(&r.key)?))).collect::<Vec<_>>();
    one.requires.iter().filter_map(|r| {
        let (there, what) = (offers(r), if r.optional { "makes use of" } else { "requires" });
        let why = match there.iter().find(|(_, version)| satisfies(version, &r.range)).or(there.first()) {
            None if r.optional => return None,
            None if one.when.contains(&r.key) => return Some(format!("is only used while \"{}\" holds, and nobody would say whether it does", r.name)),
            None => "nobody would provide it".to_string(),
            Some((other, version)) if !satisfies(version, &r.range) => format!("{} provides {version}", version_of(other.artifact)),
            Some((other, _)) if runs.contains(other.entry) => return None,
            Some((other, _)) => format!("{} would not run", version_of(other.artifact)),
        };
        Some(format!("{what} \"{}\" {}, and {why}", r.name, r.range))
    }).collect()
}

/// A release stops nothing that runs. What is there before the edit and after it, and would run by what it says of itself before and
/// not after, is a reason to refuse it, unless whoever asks for it named that component as one that may stop. One that waits already,
/// or failed, is none, nor is one that the edit takes out.
///
/// What a component installed itself is there for as long as that component stays what it is. What another version of it will install
/// is known only while that one starts: until then it is taken to offer what those of this one do that run, and a component that is new to
/// install nothing. Nor does anybody know before that a version fails when it starts.
fn keeps_running(state: &State, was: &Entries, is: &Entries) -> Res<()> {
    let Some(may_stop) = &state.may_stop else { return Ok(()) };
    let split = (split_among(was), split_among(is));
    // Whether a fiber is still the one there is, once a composition comes to `entries`: itself, or whoever installed it.
    let stays = |f: &Fiber, entries: &Entries| {
        let root = state.fibers.values().find(|root| root.parent.is_none() && !root.retired && root.entry == calc::root_of(&f.entry));
        !f.retired && root.is_some_and(|root| entries.get(&root.entry).is_some_and(|e| e.signature == root.spec))
    };
    // One that failed is tried again where something it goes by is another then, and may well start.
    let fails_again = |f: &Fiber| {
        let family = calc::family_of(calc::root_of(&f.entry));
        let anew = |r: &Requirement| r.optional && is.values().any(|e| e.provides.iter().any(|p| p.key == r.key));
        let as_it_was = |view: &View| view.values().all(|id| state.fibers.get(id).is_some_and(|by| stays(by, is))) && !f.requires.iter().any(|r| !view.contains_key(&r.key) && anew(r));
        split.0.contains(&family) == split.1.contains(&family) && f.failure.as_ref().is_some_and(|failure| as_it_was(&failure.view))
    };
    let installed = |entries: &Entries| state.fibers.values().filter(|f| f.parent.is_some() && stays(f, entries)).map(|f| f.id.clone()).collect::<Vec<_>>();
    let before = One::all(state, was, &installed(was), &|_| true);
    let ran = running(before);
    let mut after = One::all(state, is, &installed(is), &fails_again);
    let anew = state.fibers.values().filter(|f| ran.contains(f.entry.as_str()) && f.parent.is_some() && !f.retired && !stays(f, is));
    after.extend(anew.filter_map(|f| Some(One { entry: &f.entry, artifact: &f.artifact, requires: &[], provides: &f.provides, when: &[], within: Some(is.get_key_value(calc::root_of(&f.entry))?.0), failed: false })));
    let runs = running(after.clone());
    let failed = |entry: &str| state.fibers.values().any(|f| f.entry == entry && !f.retired && f.failure.is_some());
    // (What somebody installed goes with whoever installed it, and is no other reason.)
    let stops: Vec<&One> = after.iter().filter(|one| ran.contains(one.entry) && !runs.contains(one.entry) && !failed(one.entry) && one.within.is_none_or(|by| runs.contains(by))).collect();
    let name = |entry: &str| entry.split_once('/').map_or(entry, |(_, name)| name).to_string();
    let unsaid: Vec<&&One> = stops.iter().filter(|one| !may_stop.iter().any(|said| *said == one.entry || *said == name(one.entry))).collect();
    if unsaid.is_empty() {
        return Ok(());
    }
    // Those of many scopes that would stop for the same reason are one line.
    let mut why: BTreeMap<(String, String), Vec<String>> = BTreeMap::new();
    for one in &unsaid {
        let lacks = lacks(one, &after, &runs);
        why.entry((name(one.entry), format!("{} {}", version_of(one.artifact), lacks.join("; it ")))).or_default().push(format!("\"{}\"", one.entry.split('/').next().unwrap_or_default()));
    }
    let why: Vec<String> = why.into_iter().map(|((name, why), scopes)| format!("{name} in {} {} would stop: {why}.", if scopes.len() == 1 { "scope" } else { "the scopes" }, listed(&scopes))).collect();
    // The name alone where all of that name would stop, and with its scope where some would not.
    let alone = |one: &One| after.iter().filter(|other| name(other.entry) == name(one.entry)).all(|other| stops.iter().any(|stops| stops.entry == other.entry));
    let words: BTreeSet<String> = stops.iter().map(|one| if alone(one) { name(one.entry) } else { one.entry.to_string() }).collect();
    let words = words.into_iter().collect::<Vec<_>>().join(",");
    // (A shell would take ">" for something else.)
    let words = if words.contains('>') { format!("'{words}'") } else { words };
    let entries: Vec<&str> = stops.iter().map(|one| one.entry).collect();
    let them = if entries.len() == 1 { "it" } else { "them" };
    Err(EngineError::with("WOULD_STOP", format!("{} Nothing was changed. To do it all the same, and have {them} wait until what is missing is there: --stop {words}", why.join(" ")), json!({ "stops": entries, "why": why })))
}

// ---------------------------------------------------------------- edits to the desired composition

/// Change a copy of the desired composition, look whether it can be, and only then adopt it: an edit that is refused leaves
/// everything as it was.
fn edit<T>(state: &mut State, change: impl FnOnce(&mut Desired) -> Res<T>) -> Res<T> {
    let mut draft = state.desired.clone();
    let result = change(&mut draft)?;
    let (was, is) = (effective_entries(&state.desired)?, validate(&draft, state)?);
    readable(state, &was, &is)?;
    keeps_running(state, &was, &is)?;
    // What a component may install depends on whether it runs for everybody (`install_child`). Where that changed, what
    // failed did so in another environment, and is tried again.
    let (was, is) = (split_among(&was), split_among(&is));
    for f in state.fibers.values_mut().filter(|f| f.failure.is_some()) {
        let family = calc::family_of(calc::root_of(&f.entry));
        if was.contains(&family) != is.contains(&family) {
            f.failure = None;
        }
    }
    state.desired = draft;
    Ok(result)
}

/// app.reconcile(desired): replace the whole composition. Rejected whole if invalid.
pub fn set_desired(state: &mut State, desired: Desired) -> Res<()> {
    edit(state, |draft| {
        *draft = desired;
        Ok(())
    })
}

/// What an application is to be made of, as somebody writes it and can apply it again: what `set_desired` makes of this is the same. Each component is named by its
/// version, and what an artifact says of itself is left out. A secret is only named here, as wherever it is written.
pub fn written(desired: &Desired) -> Json {
    let named = |a: &ArtifactRef| json!(format!("{}@{}", a.name, a.version));
    let audience = |a: &Audience| {
        let mut said = Map::new();
        if a.percent > 0 || a.subjects.is_empty() { said.insert("percent".into(), json!(a.percent)); }
        if !a.subjects.is_empty() { said.insert("subjects".into(), json!(a.subjects)); }
        Json::Object(said)
    };
    // (Null is what stands for something that nobody said.)
    let said = |all: Vec<(&str, Json)>| Json::Object(all.into_iter().filter(|(_, it)| !it.is_null()).map(|(what, it)| (what.to_string(), it)).collect());
    let some = |is: bool, it: Json| if is { it } else { Json::Null };
    let one = |e: &EntrySpec| {
        let variants: Map<String, Json> = e.variants.iter().map(|(name, v)| (name.clone(), said(vec![("artifact", named(&v.artifact)), ("config", v.config.clone()), ("audience", audience(&v.audience))]))).collect();
        let more = said(vec![
            ("web", e.web.as_ref().map_or(Json::Null, named)), ("config", e.config.clone()), ("audience", e.audience.as_ref().map_or(Json::Null, audience)), ("variants", some(!variants.is_empty(), Json::Object(variants))),
            ("when", some(!e.when.is_empty(), json!(e.when))), ("embed", json!(e.embed)), ("limits", json!(e.limits)),
        ]);
        match more { Json::Object(mut more) if !more.is_empty() => { more.insert("artifact".into(), named(&e.artifact)); Json::Object(more) } _ => named(&e.artifact) }
    };
    let scope = |s: &ScopeSpec| said(vec![
        ("extends", json!(s.extends)), ("abstract", some(s.is_abstract, json!(true))), ("imports", some(!s.imports.is_empty(), json!(s.imports))),
        ("components", Json::Object(s.components.iter().map(|(name, e)| (name.clone(), one(e))).collect())),
    ]);
    said(vec![("scopes", Json::Object(desired.scopes.iter().map(|(name, s)| (name.clone(), scope(s))).collect())), ("follows", json!(desired.follows))])
}

/// A change to a scope's own settings; what is left out stays as it is.
#[derive(Clone, Debug, Default, Deserialize, ts_rs::TS)]
#[ts(optional_fields = nullable)]
pub struct ScopeDef {
    pub extends: Option<String>,
    #[serde(default, rename = "abstract")]
    pub is_abstract: Option<bool>,
    pub imports: Option<BTreeMap<String, Vec<String>>>,
}

pub fn define_scope(state: &mut State, scope: &str, def: ScopeDef) -> Res<()> {
    edit(state, |draft| {
        let s = draft.scopes.entry(scope.to_string()).or_default();
        if def.extends.is_some() {
            s.extends = def.extends;
        }
        if let Some(is_abstract) = def.is_abstract {
            s.is_abstract = is_abstract;
        }
        if let Some(imports) = def.imports {
            s.imports = imports;
        }
        Ok(())
    })
}

/// app.install(...).
pub fn install_entry(state: &mut State, scope: &str, name: &str, spec: EntrySpec) -> Res<()> {
    edit(state, |draft| {
        let s = draft.scopes.entry(scope.to_string()).or_default();
        if s.components.contains_key(name) {
            return fail("EXISTS", format!("\"{name}\" is already installed in scope \"{scope}\"; replace it instead"));
        }
        s.components.insert(name.to_string(), spec);
        Ok(())
    })
}

fn not_installed<T>(scope: &str, name: &str) -> Res<T> {
    fail("NOT_FOUND", format!("\"{name}\" is not installed in scope \"{scope}\""))
}

/// A component installed by another one belongs to it: the composition never names it, so it
/// is replaced or removed only with its parent. A variant likewise belongs to its component.
fn not_a_child(state: &State, scope: &str, name: &str) -> Res<()> {
    if let Some((parent, _)) = name.rsplit_once('>') {
        if state.fibers.values().any(|f| !f.retired && f.scope == scope && f.name == name) {
            return fail("OWNED", format!("\"{name}\" was installed by \"{parent}\" and belongs to it: replace or remove \"{parent}\" instead"));
        }
    }
    if let Some((component, variant)) = name.split_once('~') {
        if state.desired.scopes.get(scope).and_then(|s| s.components.get(component)).is_some_and(|c| c.variants.contains_key(variant)) {
            return fail("OWNED", format!("\"{name}\" is the variant \"{variant}\" of \"{component}\": change, promote or remove it as that"));
        }
    }
    Ok(())
}

/// app.replace(...). The component's variants stay as they are: they are changed one by one.
/// `given`: what of `spec` was said; the rest stays as it is. None: all of it was, and what is left
/// out is nothing.
pub fn replace_entry(state: &mut State, scope: &str, name: &str, mut spec: EntrySpec, given: Option<&[String]>) -> Res<()> {
    not_a_child(state, scope, name)?;
    let stays = |field: &str| given.is_some_and(|given| !given.iter().any(|g| g == field));
    edit(state, |draft| match draft.scopes.get_mut(scope).and_then(|s| s.components.get_mut(name)) {
        Some(slot) => {
            if stays("artifact") {
                (spec.artifact, spec.manifest) = (slot.artifact.clone(), slot.manifest.clone());
            }
            if stays("config") {
                spec.config = slot.config.clone();
            }
            if stays("audience") {
                spec.audience = slot.audience.clone();
            }
            if stays("when") {
                spec.when = slot.when.clone();
            }
            if stays("embed") {
                spec.embed = slot.embed.clone();
            }
            if stays("limits") {
                spec.limits = slot.limits;
            }
            if stays("web") {
                spec.web = slot.web.clone();
            }
            if spec.variants.is_empty() {
                spec.variants = std::mem::take(&mut slot.variants);
            }
            *slot = spec;
            Ok(())
        }
        None => not_installed(scope, name),
    })
}

/// What the composition says of a component of a scope, or of the template the scope has it from.
pub fn said_of(desired: &Desired, scope: &str, name: &str) -> Res<Option<EntrySpec>> {
    Ok(chain(desired, scope)?.iter().rev().find_map(|s| desired.scopes[s].components.get(name)).cloned())
}

/// The component as this scope says it itself. One it has from a template is changed there: to
/// change it here would change it for others, or cut this scope off from what the template says next.
fn component<'a>(draft: &'a mut Desired, scope: &str, name: &str) -> Res<&'a mut EntrySpec> {
    let said = chain(draft, scope).unwrap_or_default().into_iter().rev().find(|s| draft.scopes[s].components.contains_key(name));
    if let Some(from) = said.filter(|s| s != scope) {
        return fail("NOT_FOUND", format!("scope \"{scope}\" has \"{name}\" from \"{from}\": change it there, for every scope that has it from there"));
    }
    match draft.scopes.get_mut(scope).and_then(|s| s.components.get_mut(name)) {
        Some(slot) => Ok(slot),
        None => not_installed(scope, name),
    }
}

fn no_variant<T>(scope: &str, name: &str, variant: &str) -> Res<T> {
    fail("NOT_FOUND", format!("\"{name}\" has no variant \"{variant}\" in scope \"{scope}\""))
}

/// Run a variant of a component beside it, for an audience; or change the one of that name.
/// Changing only its audience restarts nothing.
pub fn set_variant(state: &mut State, scope: &str, name: &str, variant: &str, spec: VariantSpec) -> Res<()> {
    edit(state, |draft| {
        component(draft, scope, name)?.variants.insert(variant.to_string(), spec);
        Ok(())
    })
}

/// Take a variant away: everyone is back on the component itself.
pub fn remove_variant(state: &mut State, scope: &str, name: &str, variant: &str) -> Res<()> {
    edit(state, |draft| match component(draft, scope, name)?.variants.remove(variant) {
        Some(_) => Ok(()),
        None => no_variant(scope, name, variant),
    })
}

/// Make a variant the component: its artifact and configuration become the component's, for
/// whoever the component is offered to, and the variant is gone.
pub fn promote_variant(state: &mut State, scope: &str, name: &str, variant: &str) -> Res<()> {
    edit(state, |draft| {
        let slot = component(draft, scope, name)?;
        let Some(v) = slot.variants.remove(variant) else { return no_variant(scope, name, variant) };
        slot.artifact = v.artifact;
        slot.manifest = v.manifest;
        slot.config = v.config;
        Ok(())
    })
}

/// A component's releases, for whoever steers them: what runs, what runs beside it and whom
/// each is offered to. Not how any of it is configured, nor who the people are.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Releases {
    pub artifact: String,
    pub variants: BTreeMap<String, Beside>,
    /// Stands for all of this, and the configuration: what somebody decides on seeing one state
    /// is not done to another.
    pub seen: String,
    /// The template the scope has it from, if it does not say it itself: its releases are changed
    /// there, for every scope that has it from there.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub from: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
pub struct Beside {
    pub artifact: String,
    pub percent: u32,
    /// How many are listed by name besides.
    pub named: u32,
    /// Stands for what it is, version and configuration, and not for whom it is offered to.
    pub seen: String,
}

fn version_of(a: &ArtifactRef) -> String {
    format!("{}@{}", a.name, a.version)
}

/// FNV-1a, 64 bits: it tells two states apart, and is no secret and no proof.
fn seen(what: &Json) -> String {
    format!("{:016x}", stable(what).bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)))
}
fn what_it_is(artifact: &ArtifactRef, config: &Json) -> String {
    seen(&json!([artifact, config]))
}

fn releases_of(slot: &EntrySpec) -> Releases {
    let variants = slot.variants.iter().map(|(name, v)| (name.clone(), Beside { artifact: version_of(&v.artifact), percent: v.audience.percent, named: v.audience.subjects.len() as u32, seen: what_it_is(&v.artifact, &v.config) })).collect();
    Releases { artifact: version_of(&slot.artifact), variants, seen: seen(&json!(slot)), from: None }
}

/// Every component a scope runs, its own and what it has from a template, by entry.
pub fn releases(state: &State) -> BTreeMap<String, Releases> {
    let mut out = BTreeMap::new();
    for scope in state.desired.scopes.iter().filter(|(_, s)| !s.is_abstract).map(|(scope, _)| scope) {
        // The nearest says it, as in `effective_entries`.
        for said in chain(&state.desired, scope).unwrap_or_default() {
            for (name, slot) in &state.desired.scopes[&said].components {
                out.insert(format!("{scope}/{name}"), Releases { from: (said != *scope).then(|| said.clone()), ..releases_of(slot) });
            }
        }
    }
    out
}

fn as_seen(state: &mut State, scope: &str, name: &str, seen: &str) -> Res<()> {
    let now = releases_of(component(&mut state.desired, scope, name)?);
    if now.seen == seen { Ok(()) } else { fail("STALE", format!("\"{name}\" changed since: look again, and decide on what is there now")) }
}

/// Offer a variant that runs already to another share of people.
pub fn offer_variant(state: &mut State, scope: &str, name: &str, variant: &str, percent: u32, seen: &str) -> Res<()> {
    as_seen(state, scope, name, seen)?;
    edit(state, |draft| match component(draft, scope, name)?.variants.get_mut(variant) {
        Some(v) => {
            v.audience.percent = percent;
            Ok(())
        }
        None => no_variant(scope, name, variant),
    })
}

/// Take a variant away if it is still what somebody saw, whatever else has changed. `false`:
/// it was gone already. That it became everybody's in the meantime is not that.
pub fn pull_variant(state: &mut State, scope: &str, name: &str, variant: &str, seen: &str) -> Res<bool> {
    let slot = component(&mut state.desired, scope, name)?;
    match slot.variants.get(variant) {
        Some(v) if what_it_is(&v.artifact, &v.config) == seen => remove_variant(state, scope, name, variant).map(|()| true),
        Some(v) => fail("STALE", format!("\"{variant}\" of \"{name}\" is something else by now, {}: look again", version_of(&v.artifact))),
        None if what_it_is(&slot.artifact, &slot.config) == seen => fail("STALE", format!("it is what everybody has by now, as \"{name}\": it cannot be pulled, only replaced")),
        None => Ok(false),
    }
}

/// Make a variant everybody's, if the component is still as somebody saw it.
pub fn promote_seen(state: &mut State, scope: &str, name: &str, variant: &str, seen: &str) -> Res<()> {
    as_seen(state, scope, name, seen)?;
    promote_variant(state, scope, name, variant)
}

/// app.remove(...). With `force`, outstanding business obligations are abandoned and returned.
pub fn remove_entry(state: &mut State, scope: &str, name: &str, force: bool) -> Res<BTreeMap<String, Vec<String>>> {
    not_a_child(state, scope, name)?;
    let families = |desired: &Desired| -> Res<BTreeSet<String>> { Ok(effective_entries(desired)?.into_values().map(|e| e.family).collect()) };
    let before = families(&state.desired)?;
    edit(state, |draft| match draft.scopes.get_mut(scope).and_then(|s| s.components.remove(name)) {
        Some(_) => Ok(()),
        None => not_installed(scope, name),
    })?;
    let mut abandoned = BTreeMap::new();
    if force {
        let after = families(&state.desired)?;
        for family in before.difference(&after) {
            if let Some(ids) = state.obligations.remove(family) {
                abandoned.insert(family.clone(), ids);
            }
        }
    }
    Ok(abandoned)
}

/// A retry is a revision in the paper; here it clears the recorded outcome so L-Begin may fire.
pub fn retry_entry(state: &mut State, entry: &str) -> Res<()> {
    match state.fibers.values_mut().find(|f| f.entry == entry && !f.retired) {
        Some(f) => {
            f.failure = None;
            Ok(())
        }
        None => fail("NOT_FOUND", format!("no fiber for {entry}")),
    }
}

// ---------------------------------------------------------------- business obligations (drain policy)

/// An obligation belongs to the component, not to the variant that took it on: whichever
/// variant is there later can discharge it.
pub fn hold(state: &mut State, entry: &str, id: &str) {
    let list = state.obligations.entry(calc::family_of(entry)).or_default();
    if !list.iter().any(|x| x == id) {
        list.push(id.to_string());
    }
}

pub fn release(state: &mut State, entry: &str, id: &str) {
    let family = calc::family_of(entry);
    if let Some(list) = state.obligations.get_mut(&family) {
        list.retain(|x| x != id);
        if list.is_empty() {
            state.obligations.remove(&family);
        }
    }
}

/// The support set (Definition 74) of the desired composition: the entries that will be active
/// once the system settles. It is a function of declarations alone, so it can be computed before
/// anything runs. Used to tell a transitional deactivation from a terminal one.
pub fn supported(state: &State) -> Res<BTreeSet<String>> {
    Ok(supported_among(state, &effective_entries(&state.desired)?))
}

fn supported_among(state: &State, all: &Entries) -> BTreeSet<String> {
    running(One::all(state, all, &[], &|_| true)).into_iter().map(str::to_string).collect()
}

/// A component as far as it matters for whether it runs: one that a composition asks for, or one that another installed.
#[derive(Clone)]
struct One<'a> {
    entry: &'a str,
    artifact: &'a ArtifactRef,
    requires: &'a [Requirement],
    provides: &'a [Provision],
    when: &'a [String],
    /// Whoever installed it: it is there only while that one runs.
    within: Option<&'a str>,
    /// It failed, and is not tried again.
    failed: bool,
}

impl<'a> One<'a> {
    /// What a composition comes to, and with it these fibers that others installed. `again`: whether one that has failed as
    /// things are now would do so again.
    fn all(state: &'a State, entries: &'a Entries, installed: &[String], again: &dyn Fn(&Fiber) -> bool) -> Vec<One<'a>> {
        let live: BTreeMap<&str, &Fiber> = state.fibers.values().filter(|f| !f.retired).map(|f| (f.entry.as_str(), f)).collect();
        let failed = |f: &Fiber| calc::failed(state, f) && again(f);
        let asked = entries.values().map(|e| One {
            entry: &e.entry, artifact: &e.spec.artifact, requires: &e.requires, provides: &e.provides, when: &e.when, within: None,
            failed: live.get(e.entry.as_str()).is_some_and(|f| f.spec == e.signature && failed(f)),
        });
        let installed = installed.iter().filter_map(|id| state.fibers.get(id)).map(|f| One {
            entry: &f.entry, artifact: &f.artifact, requires: &f.requires, provides: &f.provides, when: &f.when,
            within: f.parent.as_ref().and_then(|p| state.fibers.get(p)).map(|p| p.entry.as_str()), failed: failed(f),
        });
        asked.chain(installed).collect()
    }
    /// The version in which it offers this, if it does.
    fn offers(&self, key: &str) -> Option<&'a str> {
        self.provides.iter().find(|p| p.key == key).map(|p| p.version.as_deref().unwrap_or("0.0.0"))
    }
}

/// Those that run once nothing moves any more: each that has all it requires of others that run.
fn running<'a>(all: Vec<One<'a>>) -> BTreeSet<&'a str> {
    // What was installed by one that does not run is not there, and nobody waits for it. Whoever runs without it may have installed
    // something as well, and that is there then: so what is gone is found out anew each time, for all of them. (Two that could do
    // without what the other one installed would go to and fro for good: after so many rounds, what is gone stays gone.)
    let (mut gone, mut rounds): (BTreeSet<&'a str>, usize) = (BTreeSet::new(), 0);
    loop {
        let there: Vec<&One<'a>> = all.iter().filter(|one| !gone.contains(one.entry)).collect();
        // (One that failed is waited for by whoever could do without.)
        let mut offered: BTreeMap<&str, Vec<(&str, &str)>> = BTreeMap::new();
        for one in &there {
            for p in one.provides {
                offered.entry(&p.key).or_default().push((one.entry, p.version.as_deref().unwrap_or("0.0.0")));
            }
        }
        let has = |set: &BTreeSet<&str>, r: &Requirement| match offered.get(r.key.as_str()) {
            None => r.optional,
            Some(by) => by.iter().any(|(entry, version)| set.contains(entry) && satisfies(version, &r.range)),
        };
        let mut set: BTreeSet<&'a str> = BTreeSet::new();
        loop {
            let had = set.len();
            for one in there.iter().filter(|one| !one.failed) {
                if !set.contains(one.entry) && one.within.is_none_or(|by| set.contains(by)) && one.requires.iter().all(|r| has(&set, r)) {
                    set.insert(one.entry);
                }
            }
            if set.len() == had {
                break;
            }
        }
        let mut next: BTreeSet<&'a str> = all.iter().filter(|one| one.within.is_some_and(|by| !set.contains(by))).map(|one| one.entry).collect();
        if rounds > all.len() {
            next.extend(&gone);
        }
        if next == gone {
            return set;
        }
        (gone, rounds) = (next, rounds + 1);
    }
}

/// Drain policy. A leaving fiber that declared `drain` keeps its service registrations, and keeps
/// its own providers installed through the unload guard, while its entry has business
/// obligations outstanding. Only a terminal departure is pinned: one after which the desired
/// composition will not run the component again, in any variant. A replacement, a restart or a
/// variant leaving while another stays is never pinned, because obligations belong to the
/// component and carry over to whichever of its fibers is there next.
pub fn pinned(state: &State, f: &Fiber, support: &BTreeSet<String>) -> bool {
    if !(f.drain && f.parent.is_none() && f.state == Lifecycle::Unloading) {
        return false;
    }
    let family = calc::family_of(&f.entry);
    state.obligations.get(&family).is_some_and(|l| !l.is_empty()) && !support.iter().any(|e| calc::family_of(e) == family)
}

/// A component that is starting installs one of its own, `name` (calculus::instantiate). Its id.
pub fn install_child(state: &mut State, fiber: &str, episode: u64, name: &str, spec: EntrySpec) -> Res<String> {
    let Some(parent) = state.fibers.get(fiber).cloned() else { return fail("NO_FIBER", format!("no fiber {fiber}")) };
    if !valid_name(name) {
        return fail("BAD_NAME", format!("\"{name}\" is not a valid component name"));
    }
    let calc::Described { requires, provides, mut when } = calc::describe(&parent.scope, name, &spec.manifest, &[], &|c| Ok(realm_under(state, &parent, c)))?;
    // What is asked before a component is used is asked before what it installs is.
    when.extend(parent.when.iter().cloned());
    when.sort();
    when.dedup();
    let root = calc::family_of(calc::root_of(&parent.entry));
    if provides.iter().any(|p| p.kind == Kind::Cap) && split_families(&state.desired)?.contains(&root) {
        return fail("UNSPLITTABLE", format!("\"{name}\" provides a capability, and \"{root}\" runs for part of the traffic: what it installs cannot provide capabilities"));
    }
    let child = FiberSpec {
        entry: format!("{}>{}", parent.entry, name), scope: parent.scope.clone(), name: format!("{}>{}", parent.name, name), parent: Some(fiber.to_string()),
        spec: stable(&json!({ "digest": spec.artifact.digest, "config": spec.config })), artifact: spec.artifact, config: spec.config, manifest: spec.manifest, requires, provides, when,
    };
    calc::instantiate(state, fiber, episode, child)
}

// ---------------------------------------------------------------- scheduling

fn spec_for(e: &EffectiveEntry) -> FiberSpec {
    FiberSpec {
        entry: e.entry.clone(), scope: e.scope.clone(), name: e.name.clone(), parent: None, artifact: e.spec.artifact.clone(), config: e.spec.config.clone(),
        manifest: e.spec.manifest.clone(), requires: e.requires.clone(), provides: e.provides.clone(), when: e.when.clone(), spec: e.signature.clone(),
    }
}

/// Every step the rules allow at this state, in a canonical order: orchestration first, then
/// deactivations, then activations. Any order of taking them reaches the same settled structure
/// (Theorem 80); the canonical order just makes a run reproducible.
pub fn enabled_steps(state: &State) -> Res<Vec<Step>> {
    Ok(steps_among(state, &effective_entries(&state.desired)?))
}

/// What the desired composition comes to (`effective_entries`). No step changes that: it is worked out
/// again after an edit.
pub type Entries = BTreeMap<String, EffectiveEntry>;

fn steps_among(state: &State, entries: &Entries) -> Vec<Step> {
    let mut steps = Vec::new();
    let fibers: Vec<&Fiber> = state.fibers.values().collect();
    for f in &fibers {
        if f.parent.is_some() || f.retired {
            continue;
        }
        if !entries.get(&f.entry).is_some_and(|e| e.signature == f.spec) {
            steps.push(Step::Retire { fiber: f.id.clone() });
        }
    }
    for f in &fibers {
        if f.retired && f.state == Lifecycle::Inactive && !fibers.iter().any(|c| c.parent.as_deref() == Some(&f.id)) {
            steps.push(Step::Remove { fiber: f.id.clone() });
        }
    }
    for e in entries.values() {
        if fibers.iter().any(|f| f.entry == e.entry) {
            continue;
        }
        if calc::conflicts(state, &e.entry, &e.provides).is_empty() {
            steps.push(Step::Insert { entry: e.entry.clone() });
        }
    }
    let turned = |f: &Fiber| calc::target(state, f) != f.view;
    for f in &fibers {
        if f.state == Lifecycle::Active && turned(f) {
            steps.push(Step::Leave { fiber: f.id.clone() });
        }
    }
    for f in &fibers {
        if f.state == Lifecycle::Reloading && turned(f) {
            steps.push(Step::Divert { fiber: f.id.clone() });
        }
    }
    if fibers.iter().any(|f| f.state == Lifecycle::Unloading) {
        let support = supported_among(state, entries);
        for f in &fibers {
            if f.state == Lifecycle::Unloading && !calc::relied(state, f) && !pinned(state, f, &support) {
                steps.push(Step::Unload { fiber: f.id.clone() });
            }
        }
    }
    // What one installed the last time has to be gone before it begins again.
    let parents: BTreeSet<&str> = fibers.iter().filter_map(|f| f.parent.as_deref()).collect();
    for f in &fibers {
        if f.state == Lifecycle::Inactive && !parents.contains(f.id.as_str()) && calc::target(state, f).is_some() && !calc::failed(state, f) {
            steps.push(Step::Begin { fiber: f.id.clone() });
        }
    }
    steps
}

pub fn next_step(state: &State) -> Res<Option<Step>> {
    Ok(enabled_steps(state)?.into_iter().next())
}

/// Take one step. A "begin" only opens the episode: the host then runs the component's
/// activation, reporting each effect with calculus::register and ending with finish or
/// fail_activation.
pub fn apply_step(state: &mut State, step: &Step) -> Res<Event> {
    let entries = effective_entries(&state.desired)?;
    apply_among(state, step, &entries)
}

fn apply_among(state: &mut State, step: &Step, entries: &Entries) -> Res<Event> {
    let mut event = Event { kind: step.name().to_string(), ..Default::default() };
    match step {
        Step::Insert { entry } => {
            let Some(e) = entries.get(entry) else { return fail("NOT_ENABLED", format!("{entry} is not in the desired composition")) };
            event.fiber = calc::insert(state, spec_for(e))?;
            return Ok(event);
        }
        Step::Retire { fiber } => calc::retire(state, fiber)?,
        Step::Remove { fiber } => calc::remove(state, fiber)?,
        Step::Begin { fiber } => event.episode = Some(calc::begin(state, fiber)?),
        Step::Leave { fiber } => calc::leave(state, fiber)?,
        Step::Divert { fiber } => calc::divert(state, fiber, false)?,
        Step::Unload { fiber } => {
            let support = supported_among(state, entries);
            let is_pinned = state.fibers.get(fiber).is_some_and(|f| pinned(state, f, &support));
            calc::unload(state, fiber, is_pinned)?
        }
    }
    event.fiber = step.subject().to_string();
    Ok(event)
}

/// Take every step the rules allow, and every step those allow, until whatever is left waits for a
/// component that is activating. A component that has nothing to do when it activates is done with
/// it here. What deactivates goes first, so nothing is begun that is about to leave; what may begin
/// begins together, for components that wait for nothing of each other activate side by side.
pub fn advance(state: &mut State, entries: &Entries) -> Res<Vec<(Step, Event)>> {
    let mut taken = Vec::new();
    loop {
        let (steps, before, mut refused) = (steps_among(state, entries), taken.len(), None);
        let nothing_leaves = steps.iter().all(|step| matches!(step, Step::Begin { .. }));
        for step in steps {
            if !nothing_leaves && matches!(step, Step::Begin { .. }) {
                continue;
            }
            let event = match apply_among(state, &step, entries) {
                Ok(event) => event,
                // One taken just before may have changed that. If it is still to be done, it is
                // among the next.
                Err(e) => {
                    refused = refused.or(Some(e));
                    continue;
                }
            };
            let done = match &step {
                Step::Begin { fiber } if state.fibers[fiber].activate.is_none() => {
                    calc::finish(state, fiber, event.episode.unwrap_or_default())?;
                    Some(Event { kind: "finish".to_string(), ..event.clone() })
                }
                _ => None,
            };
            taken.push((step.clone(), event));
            taken.extend(done.map(|event| (step, event)));
        }
        if taken.len() == before {
            // What was taken is said, and what was refused with nothing left to take is refused again.
            return match refused {
                Some(e) if taken.is_empty() => Err(e),
                _ => Ok(taken),
            };
        }
    }
}

/// After a crash, any activation that was in flight is gone: route its fiber out through
/// unloading, which withdraws exactly what that episode had registered.
pub fn recover(state: &mut State) -> Vec<Event> {
    let interrupted: Vec<(String, Option<u64>)> = state.fibers.values().filter(|f| f.state == Lifecycle::Reloading).map(|f| (f.id.clone(), f.episode)).collect();
    interrupted.into_iter().filter_map(|(id, episode)| abandon(state, &id, episode?)).collect()
}

/// The same for one activation, which its host could not carry through. That says nothing about the
/// component, so nothing is held against it, and it may begin again. None: it was out already.
pub fn abandon(state: &mut State, id: &str, episode: u64) -> Option<Event> {
    let running = state.fibers.get(id).is_some_and(|f| f.episode == Some(episode));
    (running && calc::divert(state, id, true).is_ok()).then(|| Event { kind: "recover".to_string(), fiber: id.to_string(), episode: Some(episode) })
}

/// Nothing more can happen without outside input.
pub fn settled(state: &State) -> Res<bool> {
    Ok(enabled_steps(state)?.is_empty() && !state.fibers.values().any(|f| f.state == Lifecycle::Reloading))
}

/// quiet(γ) (Definition 53), extended to admit failed fibers (Section 4.4).
pub fn quiet(state: &State) -> Res<bool> {
    Ok(settled(state)? && state.fibers.values().all(|f| matches!(f.state, Lifecycle::Inactive | Lifecycle::Active)))
}

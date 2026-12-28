//! Signing in. The login team's component.
//!
//! The screens where someone says who they are, and the entry in the top bar that says who
//! the shell thinks they are. It sends what was typed to the login team's own routes and
//! tells the shell which property of the answer is the new session; it never sees a session
//! itself. Everything else on every screen learns who is looking from the host.
//!
//! Built once for each shell, from this source: for the shop (customers sign in or join, visitors
//! may look around), and with feature "handheld", "register" or "office" for screens where staff
//! sign in with a badge and nothing shows until they have.
//!
//! In the shop, customers also see here which assistants they let in, and disconnect them.
//!
//! Configuration: `hint`, a line under the form (which accounts a demonstration has).
use appd::screens::{chosen, to, Panel, Way};
use appd::{blocks::{column, line, post, send, text, time, Block, Format, InputKind, TextStyle::Caption}, text as words, *};

component!(handle);

const STAFF: bool = cfg!(any(feature = "handheld", feature = "register", feature = "office"));
const FACE: screens::Face = screens::Face { shell: if cfg!(feature = "handheld") { "handheld.ui" } else if cfg!(feature = "register") { "register.ui" } else if cfg!(feature = "office") { "office.ui" } else { "shop.ui" }, team: "Login" };

/// Who is looking, if they have an account.
fn account() -> Option<Value> {
    let me = subject()?;
    call("identity", "profile", json!([me])).ok().filter(|found| !found.is_null())
}

fn first(name: &Value) -> String {
    words(name).split(' ').next().unwrap_or_default().to_string()
}

fn head(eyebrow: &str, title: &str) -> Block {
    column([look::eyebrow(eyebrow), look::title(title)]).style(style! { gap: 4 })
}

/// What there is to type, and the button that signs someone in with it: the answer's `token` is their session from then on.
fn form(eyebrow: &str, title: &str, fields: &[(&str, &str, InputKind)], label: &str, path: &str, body: Value, then: &str) -> Vec<Block> {
    let enter = post(path, body).session("token").go(then);
    let mut form = vec![head(eyebrow, title)];
    form.extend(fields.iter().map(|(name, label, kind)| look::field(name, label, kind.clone(), &enter)));
    form.push(look::button(label, enter));
    form
}
/// To sign in or to join, and from there on to where the person was headed.
fn there(screen: &str, then: &str) -> Value {
    to(screen, &[("then", then)][..usize::from(!then.is_empty())])
}
fn hint() -> Option<Block> {
    Some(words(&config()["hint"])).filter(|hint| !hint.is_empty()).map(look::quiet)
}

fn handle(r: &Request) -> Result {
    let asked = screens::Asked::of(r.arg(0));
    // Where to go once signed in: where the person was headed, or home.
    let then = if asked.id.is_empty() { "home".to_string() } else { asked.id.clone() };
    match r.target() {
        ("activate", _) => {
            // "account/checkout": sign in, then go on to the checkout.
            FACE.screen("account/:then", "")?;
            FACE.nav(Way::new("account").label(if STAFF { "You" } else { "Sign in" }).to("account").icon("user").order(100).entrypoint("Who").alike())?;
            FACE.panel(Panel::new("account").screen("account").entrypoint("Account"))?;
            if STAFF {
                FACE.screen("sign-in", "Sign in")?;
                FACE.panel(Panel::new("sign-in").screen("sign-in").entrypoint("Staff"))?;
            } else {
                FACE.panel(Panel::new("assistants").screen("account").entrypoint("Assistants").order(20))?;
                FACE.screen("join/:then", "Join")?;
                FACE.panel(Panel::new("join").screen("join").entrypoint("Join"))?;
            }
            Ok(Value::Null)
        }
        ("Who", "badge") => Ok(match account() {
            Some(account) => json!({ "label": first(&account["name"]) }),
            None if STAFF => Value::Null,
            None => json!({}),
        }),
        ("Staff", "render") => {
            let body = json!({ "login": chosen("badge"), "password": chosen("pin") });
            let form = form("Staff", "Start your shift", &[("badge", "Badge number", InputKind::Text), ("pin", "PIN", InputKind::Pin)], "Sign in", "/sessions", body, "home");
            look::show_titled(r, "Sign in", form.into_iter().chain(hint()).collect::<Vec<_>>())
        }
        ("Account", "render") => match account() {
            Some(account) => {
                let mut panel = vec![
                    head(if STAFF { "On shift" } else { "Your account" }, &format!("Hello, {}", first(&account["name"]))),
                    column([
                        look::detail("Name", words(&account["name"])),
                        look::detail(if STAFF { "Badge" } else { "Email" }, words(&account["login"])),
                        look::detail(if STAFF { "Staff number" } else { "Customer number" }, words(&account["id"])),
                    ])
                    .style(style! { gap: 10 }),
                ];
                if !STAFF {
                    panel.push(look::link("Your orders", to("orders", &[])));
                }
                panel.push(look::other("Sign out", send("DELETE", "/sessions/current", Value::Null).session("").go("home")));
                look::show_titled(r, "Account", panel)
            }
            None => {
                let body = json!({ "login": chosen("email"), "password": chosen("password") });
                let mut form = form("Welcome back", "Sign in", &[("email", "Email", InputKind::Email), ("password", "Password", InputKind::Password)], "Sign in", "/sessions", body, &then);
                form.push(look::link("New here? Create an account", there("join", &asked.id)));
                look::show_titled(r, "Sign in", form.into_iter().chain(hint()).collect::<Vec<_>>())
            }
        },
        ("Assistants", "render") => {
            let all = if account().is_some() { assistants::list()? } else { vec![] };
            if all.is_empty() {
                return screens::hide();
            }
            let entries = all.iter().map(|one| {
                // What it calls itself is its own to choose; where it is from is not.
                let from = one.address.split("://").last().unwrap_or("").split('/').next().unwrap_or("");
                let may = if one.acts { "It can look things up, and act for you." } else { "It can only look things up." };
                let about = [
                    text(one.name.as_str()).style(style! { font_weight: 600 }),
                    line([text(format!("{from}, connected ")), time(one.since as i64, Format::Day), text(format!(". {may}"))]).style(style! { text_style: Caption, color: "soft" }),
                ];
                let leave = look::aside("Disconnect", send("DELETE", format!("/assistants/{}", one.id), Value::Null)).label(format!("Disconnect {}", one.name));
                look::entry(&Value::Null, about, [leave]).key(&one.id)
            });
            look::show(r, [look::title("Your assistants"), look::quiet("They use Hartwell as you, until you disconnect them."), column(entries.collect::<Vec<_>>()).style(style! { gap: 16 })])
        }
        ("Disconnect", _) => ok(json!({ "disconnected": assistants::cut_off(&r.http().param("id"))? })),
        ("Join", "render") => {
            let body = json!({ "name": chosen("name"), "login": chosen("email"), "password": chosen("password") });
            let fields = [("name", "Name", InputKind::Text), ("email", "Email", InputKind::Email), ("password", "Password", InputKind::Password)];
            let mut form = form("Join", "Create an account", &fields, "Create account", "/accounts", body, &then);
            form.insert(1, look::quiet("Your bag comes with you, and your orders are kept in one place."));
            form.push(look::link("Already have an account? Sign in", there("account", &asked.id)));
            look::show_titled(r, "Create an account", form)
        }
        _ => unknown(r),
    }
}

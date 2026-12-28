//! Signing in, for a console whose shell says `signIn: sign-in`; and who one is there, with the way out. Only a composition where people sign in has this.
use appd::*;
use appd::screens::{Panel, Way};
use kafka_pieces::FACE;

component!(handle);

fn handle(request: &Request) -> Result {
    match request.target() {
        ("activate", _) => {
            FACE.screen("sign-in", "Sign in")?;
            FACE.panel(Panel::new("sign-in").screen("sign-in").entrypoint("SignIn"))?;
            FACE.screen("account", "Account")?;
            FACE.panel(Panel::new("account").screen("account").entrypoint("Account"))?;
            FACE.nav(Way::new("account").label("Account").to("account").icon("person").order(100).entrypoint("Who"))?;
            Ok(Value::Null)
        }
        ("Who", "badge") => Ok(json!({ "label": who()?["name"] })),
        ("SignIn", "render") => screens::show(vec![
            json!({ "head": { "title": "Sign in" } }),
            json!({ "form": {
                "name": "sign-in", "inputs": [{ "name": "login", "label": "Name" }, { "name": "password", "label": "Password", "secret": true }], "would": { "pieces": [], "button": "Sign in" },
                "does": [{ "label": "Sign in", "method": "POST", "path": "/sessions", "body": { "login": screens::chosen("login"), "password": screens::chosen("password") }, "session": "token" }],
            } }),
        ]),
        ("Account", "render") => {
            let me = who()?;
            screens::show(vec![
                json!({ "head": { "title": me["name"] } }),
                json!({ "pairs": { "pairs": [{ "label": "Groups", "as": "text", "is": { "is": list(&me["groups"]).iter().map(text).collect::<Vec<_>>().join(", "), "none": "none" } }] } }),
                json!({ "form": { "name": "sign-out", "inputs": [], "would": { "pieces": [], "button": "Sign out", "quiet": true }, "does": [{ "label": "Sign out", "method": "DELETE", "path": "/sessions/current", "session": "" }] } }),
            ])
        }
        _ => unknown(request),
    }
}

fn who() -> Result { call("identity", "profile", json!([subject()])) }

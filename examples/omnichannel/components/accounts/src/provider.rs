//! Signing in on somebody else's page, over OpenID Connect: at the provider whom the composition names. What people type
//! there to say who they are is typed there, and is neither seen nor kept here.
//!
//! 1. The screen has a button with the provider's address, made here (`way`). In it are a `state` and a `nonce`, and the
//!    hash of a `verifier` (PKCE). All three follow from the time, some chance, who is at the screen and a secret that
//!    only this component is given: so nothing is stored for those who only look.
//! 2. They come back with a code, and with the `state` (`arrived`). It counts for whoever it was made for, for an hour,
//!    and once. The code is changed for a token, with the `verifier` and with the key that the host adds: a code that
//!    somebody else got hold of is worth nothing.
//! 3. The token says who they are. It is believed if the provider signed it, for this shop, just now, and with the
//!    `nonce` (`doubt`).
use appd::*;
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use hmac::{Hmac, Mac};
use rsa::{sha2::Sha256 as Signed, BoxedUint, Pkcs1v15Sign, PublicKey};
use sha2::{Digest, Sha256};

use crate::{hex, key_of, same};

const HOUR: u64 = 3_600_000;
/// Whoever keeps the time elsewhere may be a minute off.
const OFF: i64 = 60;

/// What one try goes by.
struct Try {
    state: String,
    nonce: String,
    verifier: String,
}

impl Try {
    fn of(secret: &str, begun: &str, me: &str) -> Try {
        let says = |what: &str| {
            let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).expect("a secret of any length will do");
            mac.update(format!("{what}\n{begun}\n{me}").as_bytes());
            hex(&mac.finalize().into_bytes())
        };
        Try { state: format!("{begun}.{}", says("state")), nonce: says("nonce"), verifier: says("verifier") }
    }
    /// The one that somebody is back from, where it was theirs and has not been over for long.
    fn back(secret: &str, state: &str, me: &str, now: u64) -> Option<Try> {
        let (begun, _) = state.rsplit_once('.')?;
        let at: u64 = begun.split_once('-')?.0.parse().ok()?;
        let it = Try::of(secret, begun, me);
        (same(&it.state, state) && at <= now && now - at <= HOUR).then_some(it)
    }
}

fn provider(what: &str) -> String {
    text(&config()["provider"][what])
}

/// The secret, or a refusal where the composition names none, or one that is not kept here.
fn secret() -> Result<String> {
    match text(&config()["secret"]) {
        none if none.is_empty() => refuse(503, "nobody can sign in here: the composition names no secret for it, or one that the origin does not have"),
        secret => Ok(secret),
    }
}

/// Where whoever is at the screen signs in. The device puts in where they come back to.
pub fn way(me: &str) -> Result {
    let it = Try::of(&secret()?, &format!("{}-{}", now(), uuid()), me);
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(it.verifier.as_bytes()));
    let asks = address(
        "?response_type=code&scope=openid%20email%20profile&code_challenge_method=S256&client_id=:client&state=:state&nonce=:nonce&code_challenge=:challenge",
        &[("client", &provider("client")), ("state", &it.state), ("nonce", &it.nonce), ("challenge", &challenge)],
    )?;
    Ok(json!(format!("{}{asks}&redirect_uri={{back}}", provider("authorize"))))
}

/// They are back: who they are, as the provider says it (`sub`, `name`, `email`).
pub fn arrived(came: &Value, me: &str) -> Result {
    let (said, again) = (&came["said"], |why: &str| refuse(401, "That did not work. Sign in again.").why(why));
    let state = text(&said["state"]);
    let Some(it) = Try::back(&secret()?, &state, me, now()) else { return again("state") };
    if !said["iss"].is_null() && text(&said["iss"]) != provider("issuer") {
        return again("issuer");
    }
    match text(&said["error"]).as_str() {
        "" => {}
        "access_denied" => return refuse(401, "You are not signed in.").why("denied"),
        _ => return again("provider"),
    }
    if entity("try", &key_of(&state), "ends", json!([]))? != true {
        return again("used");
    }
    let asks = json!({ "grant_type": "authorization_code", "code": said["code"], "redirect_uri": came["at"], "code_verifier": it.verifier });
    let answer = outside_http("POST", "provider", &provider("token"), asks)?;
    let token = text(&answer["body"]["id_token"]);
    let Some(token) = Token::read(&token).filter(|_| answer["status"] == 200) else { return again("code") };
    if !token.signed_with(&key(&token.head["kid"])?) {
        return again("signature");
    }
    match doubt(&token.says, &provider("issuer"), &provider("client"), &it.nonce, now()) {
        Some(why) => again(why),
        None => Ok(token.says),
    }
}

/// The provider's key of this name. It is asked for its keys where the name is new, and once a day: one that it no longer has is believed no more.
fn key(name: &Value) -> Result {
    let find = |keys: &Value| list(&keys["keys"]).into_iter().find(|key| key["kid"] == *name);
    let kept = entity("keys", "provider", "get", json!([]))?;
    if let Some(key) = find(&kept).filter(|_| now().saturating_sub(kept["at"].as_u64().unwrap_or(0)) < 24 * HOUR) {
        return Ok(key);
    }
    let said = outside_http("GET", "provider", &provider("keys"), Value::Null)?;
    if said["status"] != 200 {
        return refuse(503, "the provider does not say its keys");
    }
    Ok(find(&entity("keys", "provider", "keep", json!([{ "keys": said["body"]["keys"], "at": now() }]))?).unwrap_or(Value::Null))
}

pub fn on_try(r: &Request) -> Result {
    match r.method.as_str() {
        // The first time only.
        "ends" => {
            let first = state::get("over").is_none();
            state::put("over", &json!(true));
            Ok(json!(first))
        }
        _ => unknown(r),
    }
}
pub fn on_keys(r: &Request) -> Result {
    match r.method.as_str() {
        "get" => {}
        "keep" => state::put("keys", r.arg(0)),
        _ => return unknown(r),
    }
    Ok(state::get("keys").unwrap_or(Value::Null))
}

/// A token as the provider writes it: `head.says.signature`, each in base64.
struct Token {
    head: Value,
    says: Value,
    text: String,
    signature: Vec<u8>,
}

impl Token {
    fn read(token: &str) -> Option<Token> {
        let (text, signature) = token.rsplit_once('.')?;
        let (head, says) = text.split_once('.')?;
        let read = |part: &str| URL_SAFE_NO_PAD.decode(part).ok();
        let json = |part: &str| serde_json::from_slice::<Value>(&read(part)?).ok().filter(Value::is_object);
        Some(Token { head: json(head)?, says: json(says)?, text: text.into(), signature: read(signature)? })
    }
    /// RS256, and nothing that the token itself might prefer; with a key of 2,048 bits or more.
    fn signed_with(&self, key: &Value) -> bool {
        let number = |name: &str| URL_SAFE_NO_PAD.decode(text(&key[name])).unwrap_or_default();
        let (n, e) = (number("n"), number("e"));
        let may = |name: &str, only: &str| key[name].is_null() || key[name] == only;
        let meant = self.head["alg"] == "RS256" && key["kty"] == "RSA" && may("alg", "RS256") && may("use", "sig");
        let of = |bytes: &[u8]| BoxedUint::from_be_slice_vartime(bytes);
        meant && n.len() >= 256 && PublicKey::new(of(&n), of(&e)).is_ok_and(|key| key.verify(Pkcs1v15Sign::new::<Signed>(), &<Signed as rsa::sha2::Digest>::digest(self.text.as_bytes()), &self.signature).is_ok())
    }
}

/// Why a token that the provider signed is not to be believed all the same.
fn doubt(says: &Value, issuer: &str, client: &str, nonce: &str, now: u64) -> Option<&'static str> {
    let now = (now / 1000) as i64;
    let time = |name: &str| says[name].as_f64().map(|at| at as i64);
    let meant = match &says["aud"] {
        Value::Array(all) => all.iter().any(|one| one == client) && (all.len() == 1 || says["azp"] == client),
        one => one == client,
    };
    [
        (issuer.is_empty() || says["iss"] != issuer, "issuer"),
        (client.is_empty() || !meant || !(says["azp"].is_null() || says["azp"] == client), "audience"),
        (time("exp").is_none_or(|at| at + OFF <= now) || time("iat").is_none_or(|at| at - OFF > now), "time"),
        (says["nonce"] != nonce, "nonce"),
        (text(&says["sub"]).is_empty(), "nobody"),
    ]
    .into_iter()
    .find_map(|(wrong, why)| wrong.then_some(why))
}

#[cfg(test)]
mod tests {
    use super::*;

    // A token that Node signed with a key made for this test, and thrown away.
    const TOKEN: [&str; 3] = [
        "eyJhbGciOiJSUzI1NiIsImtpZCI6Im9uZSJ9",
        "eyJpc3MiOiJodHRwczovL3Byb3ZpZGVyLmV4YW1wbGUiLCJhdWQiOiJsaWJyYXJ5Iiwic3ViIjoiYWRhIiwiZXhwIjoxMDAwNjAwLCJpYXQiOjEwMDAwMDAsIm5vbmNlIjoibiJ9",
        "FaWlrD7jUMcNi0TjPvEyZ6YAOokCbssPRatuteXOdrv5m3WNIhixxxN4oAds9OpOqU0Q0Cxal8cJlZaWpTzs994xbTCtqeNehGwgIk0WXEGN8W2RhqoQ6GUjl3OIkmLbSnOxgYuxNKu716eFAcDJDeloZDVaU_vorcGpCfkqPtLWoqJ9zh3uAd7wRfD4YE6uOgeGzec0ZXCB4v4oonSds1NomP10aaMIDhNbH-2AQl7IPJOrMxmcixTcDmHdc5YL2r2RSz6E2--GO6I02EqE7PRqFL-jDoG44CDc-B67wJiWBv2f4AdhZ5G4qB6RwQ-ttlWSFo_BWOQ4Y4Ht7VSa-A",
    ];
    fn key() -> Value {
        json!({ "kty": "RSA", "kid": "one", "e": "AQAB", "n": "moWNOVCEfk22HezU28f9f15RGwS3P8nq_2ZCl5aj6_Btcpj9Glf12qzgEmD4L7PTS4o6lEJ7rCtXPfdsHPsQ9oCUuy6YHJyzkksAixlLWuEZuCIpl7ro8SMlajCOu-s2Xa7lI0QB1gPCaVROxxCmvsmR5sQYhMnOKE-K8RiuMtY250PIuML339bFLUxXqvelM9wM6WjGVcf61x8KhRAowZiU0_uAEHBQ9s6r47lfSjIsENvLonkCi62djI29mqPsWyYeJPgpHcO0JEKmkSkoqKdk_qPya5GTajADOqf0EHpaMmUf-ZtV5XdyBmn2j4WRpuSnBdFP7mUVuAzI0UjFrQ" })
    }
    fn read(head: &str, says: &str, signature: &str) -> Token {
        Token::read(&[head, says, signature].join(".")).unwrap()
    }
    fn written(of: Value) -> String {
        URL_SAFE_NO_PAD.encode(of.to_string())
    }

    #[test]
    fn a_token_counts_as_the_provider_signed_it() {
        let [head, says, signature] = TOKEN;
        assert!(read(head, says, signature).signed_with(&key()));
        assert!(read(head, says, signature).signed_with(&with(key(), json!({ "alg": "RS256", "use": "sig" }))));
        let another = written(json!({ "iss": "https://provider.example", "aud": "library", "sub": "bea", "exp": 1000600, "iat": 1000000, "nonce": "n" }));
        assert!(!read(head, &another, signature).signed_with(&key()), "it says somebody else");
        assert!(!read(head, says, "").signed_with(&key()), "with no signature");
        for alg in ["none", "HS256", "RS512", "rs256"] {
            assert!(!read(&written(json!({ "alg": alg, "kid": "one" })), says, signature).signed_with(&key()), "{alg}");
        }
        for wrong in [json!({ "kty": "oct" }), json!({ "use": "enc" }), json!({ "alg": "RS512" }), json!({ "n": "AQAB" }), json!({ "n": null })] {
            assert!(!read(head, says, signature).signed_with(&with(key(), wrong.clone())), "{wrong}");
        }
        assert!(!read(head, says, signature).signed_with(&Value::Null), "a key that the provider does not have");
        assert!(["", "a.b", "a.b.c", "e30.W10.", "e30.e30.%%"].iter().all(|text| Token::read(text).is_none()));
    }

    #[test]
    fn a_signed_token_is_not_believed_for_that_alone() {
        let says = || Token::read(&TOKEN.join(".")).unwrap().says;
        let why = |more: Value, at: u64| doubt(&with(says(), more), "https://provider.example", "library", "n", at * 1000);
        assert_eq!(why(json!({}), 1_000_001), None);
        for (more, reason) in [
            (json!({ "iss": "https://provider.example.evil" }), "issuer"),
            (json!({ "aud": "another" }), "audience"),
            (json!({ "aud": ["another", "library"] }), "audience"),
            (json!({ "azp": "another" }), "audience"),
            (json!({ "exp": null }), "time"),
            (json!({ "iat": null }), "time"),
            (json!({ "nonce": "another" }), "nonce"),
            (json!({ "nonce": null }), "nonce"),
            (json!({ "sub": "" }), "nobody"),
            (json!({ "sub": null }), "nobody"),
        ] {
            assert_eq!(why(more.clone(), 1_000_001), Some(reason), "{more}");
        }
        assert_eq!(why(json!({ "aud": ["library"] }), 1_000_001), None);
        assert_eq!(why(json!({ "aud": ["another", "library"], "azp": "library" }), 1_000_001), None);
        // Another clock may be a minute off.
        assert_eq!([999_939, 999_940, 1_000_659, 1_000_660].map(|at| why(json!({}), at)), [Some("time"), None, None, Some("time")]);
        assert_eq!(doubt(&says(), "", "library", "n", 1_000_001_000), Some("issuer"));
    }

    #[test]
    fn a_try_is_whose_it_was_and_for_an_hour() {
        let it = Try::of("secret", "1000-chance", "ada");
        let back = |secret: &str, state: &str, me: &str, now: u64| Try::back(secret, state, me, now).map(|it| (it.nonce, it.verifier));
        assert_eq!(back("secret", &it.state, "ada", 1000 + HOUR), Some((it.nonce.clone(), it.verifier.clone())));
        assert_eq!(back("secret", &it.state, "ada", 1001 + HOUR), None, "later");
        assert_eq!(back("secret", &it.state, "ada", 999), None, "before it began");
        assert_eq!(back("secret", &it.state, "bea", 1000), None, "somebody else");
        assert_eq!(back("another", &it.state, "ada", 1000), None);
        assert_eq!(back("secret", &it.state.replace("1000", "2000"), "ada", 2000), None, "made to look younger");
        assert!(["", ".", "1000", "1000-chance", "1000-chance."].iter().all(|state| back("secret", state, "ada", 1000).is_none()));
        // None of the three gives another away, and the verifier is as long as PKCE wants it.
        assert!(it.verifier.len() == 64 && it.verifier != it.nonce && !it.state.contains(&it.verifier));
    }

    fn with(mut all: Value, more: Value) -> Value {
        for (name, value) in more.as_object().unwrap() {
            all[name] = value.clone();
        }
        all
    }
}

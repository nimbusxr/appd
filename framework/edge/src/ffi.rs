//! For an app that carries a node inside it: two functions (and the same again as Java calls them).
//!
//!   int32_t appd_edge_start(const char *config_json);   returns the port, or -1
//!   void appd_edge_forget(void);                        the system wants memory back
//!
//! `config_json` is { "node", "origin", "app", "alone"?, "bundle"?, "scopes"?, "says"?, "peers"?, "data"?, "port"?, "key"?, "caches"?,
//! "remembers"?, "word" }. `alone`: true where everything is answered in the app, with a connection and without; the origin is
//! asked for the application, and for newer versions of it, and for nothing else. `bundle`: a file with the application that such an
//! app brings along, so that it runs before it ever had a connection; the `origin` may be left out then. `scopes`, for a device the operator enrols:
//! "north,main". `key`, the secret half of this node's key as the app keeps it (32
//! random bytes, base64), for an app that has somewhere better than a file. `caches`, with a `key`
//! only: a folder for what the node compiled, which anybody may empty. `remembers`: true where it is to remember what components
//! said, in memory, for whoever is signed in. The first
//! call starts a listener on the loopback address (on `port`, or any free one) and every call
//! enrols the node it names, if it is not there yet.
//!
//! Every app on a phone reaches that address. `word` is what keeps the others out: the app makes one at
//! random each time it starts, tells nobody, and says it with each request (in `x-appd-word`); what comes
//! without it is refused. Without one nothing is started, unless `"anyone": true` says in so many words
//! that everybody on the device is answered, which is for development. Both count for the first call.
//!
//! The app then talks to
//! http://127.0.0.1:<port>/@<node>/{app}/{scope}/... exactly as it would talk to the origin,
//! and asks http://127.0.0.1:<port>/_edge/nodes/<node> how the node is doing.
use crate::http::Edge;
use crate::node::Config;
use serde_json::Value;
use std::ffi::{c_char, CStr};
use std::sync::{Arc, OnceLock};

static EDGE: OnceLock<Option<(Arc<Edge>, u16)>> = OnceLock::new();

/// # Safety
/// `config` must point to a NUL-terminated string.
#[no_mangle]
pub unsafe extern "C" fn appd_edge_start(config: *const c_char) -> i32 {
    if config.is_null() {
        return -1;
    }
    let text = CStr::from_ptr(config).to_string_lossy().into_owned();
    start(&text).map(i32::from).unwrap_or(-1)
}

/// What the nodes here remember of what components said goes. It is made again when somebody looks.
#[no_mangle]
pub extern "C" fn appd_edge_forget() {
    if let Some(Some((edge, _))) = EDGE.get() {
        edge.forget();
    }
}

/// The same for an app on Android, where `us.nimbusxr.appd.EdgeHost` declares it (`phone/java`). `context`
/// is the app's: Android checks the origin's certificate, and wants to know who asks.
#[cfg(target_os = "android")]
#[jni::jni_mangle("us.nimbusxr.appd.EdgeHost", "start")]
pub fn android_start<'a>(mut env: jni::EnvUnowned<'a>, _class: jni::objects::JClass<'a>, context: jni::objects::JObject<'a>, config: jni::objects::JString<'a>) -> jni::sys::jint {
    env.with_env(|env| -> Result<jni::sys::jint, jni::errors::Error> {
        rustls_platform_verifier::android::init_with_env(env, context)?;
        Ok(start(&config.try_to_string(env)?).map(jni::sys::jint::from).unwrap_or(-1))
    })
    .resolve::<jni::errors::ThrowRuntimeExAndDefault>()
}
#[cfg(target_os = "android")]
#[jni::jni_mangle("us.nimbusxr.appd.EdgeHost", "forget")]
pub fn android_forget<'a>(_env: jni::EnvUnowned<'a>, _class: jni::objects::JClass<'a>) {
    appd_edge_forget();
}

fn start(text: &str) -> Option<u16> {
    let said: Value = serde_json::from_str(text).ok()?;
    let get = |key: &str| said[key].as_str().map(str::to_string);
    let (edge, port) = EDGE
        .get_or_init(|| {
            let word = if said["anyone"] == Value::Bool(true) { None } else { Some(get("word").filter(|word| word.len() >= 32)?) };
            let edge = Edge::new(get("data"), word);
            let port = edge.listen(&format!("127.0.0.1:{}", said["port"].as_u64().unwrap_or(0))).ok()?;
            Some((edge, port))
        })
        .as_ref()?;
    let list = |key: &str| get(key).map(|s| s.split(',').map(str::to_string).collect::<Vec<_>>());
    let config = Config {
        pages: false, origin: get("origin").or_else(|| get("bundle").map(|_| String::new()))?.trim_end_matches('/').to_string(), alone: said["alone"] == Value::Bool(true), carried: get("bundle"), caches: get("caches"), remembers: said["remembers"] == Value::Bool(true), app: get("app")?,
        scopes: list("scopes"), says: get("says"), peers: list("peers").unwrap_or_default().iter().map(|url| url.trim_end_matches('/').to_string()).collect(), key: get("key"),
        operator: None, first: Vec::new(), authority: get("authority"), plain: false, outside: Default::default(),
    };
    // Enrolling asks the origin for the first bundle, in the background: with no connection
    // the node starts with what it kept from last time.
    let node = edge.enrol(&get("node")?, config).ok()?;
    let _ = std::thread::Builder::new().stack_size(crate::http::STACK).spawn(move || {
        let _ = node.sync();
    });
    Some(*port)
}

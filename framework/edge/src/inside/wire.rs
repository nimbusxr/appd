//! How a node inside another program reaches the origin: as that program does. In a browser, as the page
//! does and at the page's own address. Whose certificate is believed is the browser's to see to, or that
//! of whoever set workerd up (framework/host/server.capnp).
use super::{opened, parcel, paused, taken};
use crate::node::{Answered, Lost};
use serde_json::json;
use crate::waits::Within;

#[link(wasm_import_module = "host")]
extern "C" {
    fn fetch(request: *const u8, len: usize, whole: u32, silent: u32) -> i32;
}

pub use crate::front::may;

pub struct Wire;

impl Wire {
    pub fn new(_: Option<&str>) -> Result<Wire, String> {
        Ok(Wire)
    }

    /// One request, and all of its answer. `Err` where there is none, and whether it may have been heard.
    pub(crate) fn request(&self, method: &str, url: &str, headers: &[(String, String)], body: &[u8], within: Within) -> Result<Answered, Lost> {
        let request = parcel(&json!({ "method": method, "url": url, "headers": headers, "stays": within.stays }), body);
        let (said, body) = opened(taken(paused(|| unsafe { fetch(request.as_ptr(), request.len(), within.whole.as_millis() as u32, within.silent.as_millis() as u32) })));
        match said["lost"].as_str() {
            Some(why) => Err(Lost { ours: said["ours"] == json!(true), ..Lost::new(why, said["sent"] == json!(true)) }),
            None => Ok(Answered { status: said["status"].as_u64().unwrap_or(502) as u16, headers: serde_json::from_value(said["headers"].clone()).unwrap_or_default(), body }),
        }
    }
}

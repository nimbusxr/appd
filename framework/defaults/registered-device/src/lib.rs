//! Answers one condition: is this a device the application's operator registered (`appd enrol`)?
//!
//! What the condition is called is the application's. Installed as `company-device`, this answers
//! `"when": ["company-device"]`. An application that wants to know more of a device than that
//! installs something of its own under the name instead.
use appd::*;

component!(handle);

fn handle(r: &Request) -> Result {
    match r.target() {
        ("Registered", "holds") => holds(r.condition().device.is_some_and(|device| device.registered)),
        _ => unknown(r),
    }
}

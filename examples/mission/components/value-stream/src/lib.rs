//! The way something takes from its beginning until somebody has it, and of every hundred that begin
//! how many are left at each step. It goes through several teams, and may go through several
//! applications: no team sees all of it by itself.
//!
//! Configuration: `title`, `steps`: `[{ name, app, of, count, less?, customers, team }]`. `less` is
//! taken off again (what was sent back). What a step is like for customers and for team members is
//! said in words; where most are lost is not: that is counted.
use appd::*;
use mission::*;

component!(handle);

fn now_(seen: &Value) -> Value {
    let steps = list(&config()["steps"]);
    let counted = |step: &Value| {
        let one = |what: &Value| Share::between(&seen[text(&step["app"])], &json!({ "of": step["of"], "count": what, "per": { "of": step["of"], "count": [] } }), today() - 6, today()).done;
        one(&step["count"]) - if step["less"].is_null() { 0 } else { Share::between(&seen[text(&step["app"])], &json!({ "of": step["less"]["of"], "count": step["less"]["count"], "per": { "of": step["less"]["of"], "count": [] } }), today() - 6, today()).done }
    };
    let all: Vec<i64> = steps.iter().map(counted).collect();
    let begun = all.first().copied().unwrap_or(0).max(1);
    // What is under way has not been lost: a step is never said to have more than the one before it.
    let mut most = 100.0f64;
    let left: Vec<f64> = all.iter().map(|n| { most = most.min(*n as f64 * 100.0 / begun as f64); most }).collect();
    let lost = (1..left.len()).max_by(|a, b| (left[a - 1] - left[*a]).total_cmp(&(left[b - 1] - left[*b]))).unwrap_or(0);
    json!({ "of": begun, "at": lost, "steps": steps.iter().enumerate().map(|(i, step)| {
        let customers = if i == lost && left[i - 1] - left[i] > 0.5 { "This is where most people leave.".to_string() } else { text(&step["customers"]) };
        json!({ "name": step["name"], "left": left[i].round(), "customers": customers, "team": step["team"] })
    }).collect::<Vec<_>>() })
}

fn handle(r: &Request) -> Result {
    match r.target() {
        ("activate", _) => {
            register("outcomes", "stream", &installed_as(), json!({ "title": config()["title"], "order": config()["order"], "reads": reads(&config()["steps"]) }), Some("Stream"))?;
            Ok(Value::Null)
        }
        ("Stream", "now") => Ok(now_(r.arg(0))),
        _ => unknown(r),
    }
}

//! `appd edit`: an application as it is now, in somebody's editor, and applied when they close it.
use crate::ask::{part, Application, Done, Though, Wrong};
use crate::composition::{said_in, written};
use crate::json::Json;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

/// What it is made of, as a file that `appd apply` takes: what was changed by a command since somebody last did that is in it too.
pub fn get(name: &str) -> Done<Json> {
    Ok(Application(name.into()).ask("GET", "/composition", None)?.take("composition"))
}

/// The editor that whoever is here goes by, with what else they say of it (`code --wait`).
fn editor() -> String {
    ["VISUAL", "EDITOR"].into_iter().find_map(|name| std::env::var(name).ok().filter(|it| !it.trim().is_empty())).unwrap_or_else(|| "vi".into())
}
fn opened(editor: &str, file: &Path) -> Done<()> {
    match Command::new("sh").arg("-c").arg(format!("{editor} \"$1\"")).arg("appd").arg(file).status() {
        Ok(it) if it.success() => Ok(()),
        Ok(_) => Err(format!("the editor \"{editor}\" did not end well: EDITOR says which one to use").into()),
        Err(e) => Err(format!("no editor could be opened: {e}").into()),
    }
}

/// What stands above it: for whoever looks at the file, and none of the composition.
fn above(name: &str, why: Option<&str>) -> String {
    let mut said = format!("# \"{name}\", as it is now. Change it here, save it and close the editor: then it is applied.\n# Close it as it is, and nothing is changed. Comments are not kept.\n");
    if let Some(why) = why {
        said += "#\n# This was not applied:\n";
        for line in why.lines() { said += &format!("#   {line}\n"); }
    }
    said + "\n"
}
fn below(text: &str) -> &str {
    let mut at = 0;
    for line in text.split_inclusive('\n') { if line.starts_with('#') || line.trim().is_empty() { at += line.len(); } else { break; } }
    &text[at..]
}

/// Nobody else's file, and nobody else is to read what is in it.
struct Draft(PathBuf);
impl Draft {
    fn new(name: &str) -> Done<Draft> {
        let at = std::env::temp_dir().join(format!("appd-{}-{}.yaml", part(name), std::process::id()));
        let mut how = fs::OpenOptions::new();
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut how, 0o600);
        how.write(true).create_new(true).open(&at).map_err(|e| format!("{}: {e}", at.display()))?;
        Ok(Draft(at))
    }
    fn write(&self, text: &str) -> Done<()> {
        fs::File::create(&self.0).and_then(|mut file| file.write_all(text.as_bytes())).map_err(|e| format!("{}: {e}", self.0.display()).into())
    }
    /// Not applied: what somebody wrote is not thrown away.
    fn kept(&self, why: Wrong) -> Wrong {
        Wrong { message: format!("{}\nNothing was changed. What you wrote is in {}", why.message, self.0.display()), ..why }
    }
}

/// Opens it, and applies what becomes of it. It is refused where somebody else changed the application meanwhile. What cannot be read, or is refused, is opened
/// again with the reason above it, until it is right or is closed as it is. None: nothing was changed.
pub fn edit(name: &str, though: &Though) -> Done<Option<Json>> {
    let host = Application(name.into());
    let is = host.ask("GET", "/composition", None)?;
    let (was, mut text, editor) = (Though { was: Some(is.at("fingerprint").str().into()), ..though.clone() }, written(is.at("composition"))?, editor());
    let draft = Draft::new(name)?;
    let read = |text: &str| -> Done<Json> {
        draft.write(text)?;
        let (named, doc) = said_in(&draft.0.display().to_string(), None).map_err(|e| Wrong { message: e.message.replace(&format!("{}: ", draft.0.display()), ""), ..e })?;
        if named != name { return Err(format!("it says that it is \"{named}\", and this is \"{name}\": `appd apply <file>` makes another application of a file").into()); }
        Ok(doc)
    };
    let before = read(&text)?;
    let mut refused: Option<(Wrong, String)> = None;
    loop {
        let shown = above(name, refused.as_ref().map(|(why, _)| why.message.as_str())) + below(&text);
        draft.write(&shown)?;
        if let Err(e) = opened(&editor, &draft.0) { let _ = fs::remove_file(&draft.0); return Err(e); }
        text = fs::read_to_string(&draft.0).map_err(|e| format!("{}: {e}", draft.0.display()))?;
        // It was closed as it was shown, or with what was refused already.
        if let Some((why, had)) = refused.take().filter(|(_, had)| below(had) == below(&text)) {
            draft.write(&had)?;
            return Err(draft.kept(why));
        }
        let why = match read(&text) {
            Ok(doc) if doc == before => { let _ = fs::remove_file(&draft.0); return Ok(None); }
            Ok(doc) => match host.reconcile(&doc, &was) {
                Ok(it) => { let _ = fs::remove_file(&draft.0); return Ok(Some(it)); }
                // (What is in here goes by what was there before. Or nobody can say whether it was applied.)
                Err(e) if e.code == "CHANGED" => return Err(draft.kept(Wrong { message: format!("{}. `appd edit {name}` shows it as it is now", e.message), ..e })),
                Err(e) if e.unheard || e.code.is_empty() => return Err(draft.kept(e)),
                Err(e) => e,
            },
            Err(e) => e,
        };
        refused = Some((why, text.clone()));
    }
}

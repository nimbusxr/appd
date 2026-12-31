//! With what an S3 bucket is asked, where that is in a file: the one that AWS_CREDENTIALS_FILE names, as lines AWS_ACCESS_KEY_ID=… and
//! AWS_SECRET_ACCESS_KEY=…, and AWS_SESSION_TOKEN=… if there is one. It is read again when it changes, so a login that is replaced, or that is good for an
//! hour, stops nobody (ADR 159). workerd reads the same file in the same way (its `cluster/s3.rs`), and so the file counts before what is in the
//! environment here too.
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

use object_store::aws::AwsCredential;
use object_store::{CredentialProvider, Error};

/// What such a file says: nothing, if it has no login in it.
pub fn parse(text: &str) -> Option<AwsCredential> {
    let said = |name: &str| {
        let lines = text.lines().filter_map(|line| line.trim().trim_start_matches("export ").split_once('='));
        lines.filter(|(is, _)| is.trim() == name).map(|(_, value)| value.trim().trim_matches(['\'', '"']).to_owned()).last().filter(|value| !value.is_empty())
    };
    Some(AwsCredential { key_id: said("AWS_ACCESS_KEY_ID")?, secret_key: said("AWS_SECRET_ACCESS_KEY")?, token: said("AWS_SESSION_TOKEN") })
}

/// The login that is in this file whenever somebody asks.
#[derive(Debug)]
pub struct Login {
    file: PathBuf,
    had: Mutex<(Option<SystemTime>, Arc<AwsCredential>)>,
}
impl Login {
    /// `fixed`: the one that is said elsewhere, which is good until there is one in the file.
    pub fn open(file: &str, fixed: Option<AwsCredential>) -> Result<Self, String> {
        let file = PathBuf::from(file);
        let had = read(&file).or(fixed.map(|fixed| (None, Arc::new(fixed)))).ok_or_else(|| format!("{}: there is no AWS_ACCESS_KEY_ID and AWS_SECRET_ACCESS_KEY in it", file.display()))?;
        Ok(Self { file, had: Mutex::new(had) })
    }
}
fn changed(file: &Path) -> Option<SystemTime> {
    std::fs::metadata(file).and_then(|it| it.modified()).ok()
}
fn read(file: &Path) -> Option<(Option<SystemTime>, Arc<AwsCredential>)> {
    let since = changed(file);
    Some((since, Arc::new(parse(&std::fs::read_to_string(file).ok()?)?)))
}

#[async_trait::async_trait]
impl CredentialProvider for Login {
    type Credential = AwsCredential;
    async fn get_credential(&self) -> Result<Arc<AwsCredential>, Error> {
        let mut had = self.had.lock().unwrap_or_else(|e| e.into_inner());
        // (One that somebody is in the middle of writing has none in it. The last one is good until it has.)
        if changed(&self.file) != had.0 {
            if let Some(now) = read(&self.file) {
                *had = now;
            }
        }
        Ok(Arc::clone(&had.1))
    }
}

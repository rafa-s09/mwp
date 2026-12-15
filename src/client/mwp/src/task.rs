//! Changing a task's status: what `task start`, `block`, `review` and `close` share.

use crate::doc::{self, Doc};
use crate::project::{self, Result};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::{env, fs};

/// An open task loaded for a change. While it exists, no other `mwp` changes a task here.
pub struct Change {
    mwp: PathBuf,
    docs: Vec<Doc>,
    index: usize,
    _guard: fs::File,
}

impl Change {
    /// Loads the task, refusing it unless its status is one of `from`.
    pub fn begin(id: &str, from: &[&str]) -> Result<Self> {
        let mwp = project::find_mwp_dir()?;
        let guard = exclusive(&mwp)?;
        let docs = doc::load_all(&mwp)?;
        let index = docs
            .iter()
            .position(|doc| doc.kind == "task" && doc.id() == id)
            .ok_or_else(|| format!("task {id} not found"))?;
        if docs[index].closed {
            return Err(format!(
                "{id} is closed and never changes; create a new task that cites it in `refs:`"
            )
            .into());
        }
        let status = docs[index].get("status");
        if !from.contains(&status.as_str()) {
            let from = from.join(" or ");
            return Err(format!("{id} is {status}; this needs a task that is {from}").into());
        }
        Ok(Self {
            mwp,
            docs,
            index,
            _guard: guard,
        })
    }

    pub fn task(&self) -> &Doc {
        &self.docs[self.index]
    }

    pub fn docs(&self) -> &[Doc] {
        &self.docs
    }

    /// Sets front matter fields, given as YAML values.
    pub fn save(&self, fields: &[(&str, &str)]) -> Result {
        let path = self.path();
        let text = fs::read_to_string(&path)?;
        fs::write(&path, with_fields(text, fields))?;
        Ok(())
    }

    /// Sets the status and moves the file to `tasks/done/`. Returns its new path.
    pub fn close(&self, status: &str) -> Result<String> {
        let from = self.path();
        let name = from.file_name().ok_or("the task has no file name")?;
        let done = self.mwp.join("tasks").join("done");
        let to = done.join(name);
        if to.exists() {
            return Err(format!("{} already exists", to.display()).into());
        }
        fs::create_dir_all(&done)?;

        let original = fs::read_to_string(&from)?;
        fs::write(&from, with_fields(original.clone(), &[("status", status)]))?;
        if let Err(e) = fs::rename(&from, &to) {
            fs::write(&from, original)?;
            return Err(format!("cannot move the task to tasks/done/: {e}").into());
        }
        Ok(format!("mwp/tasks/done/{}", name.to_string_lossy()))
    }

    fn path(&self) -> PathBuf {
        self.mwp.join(self.task().path.trim_start_matches("mwp/"))
    }
}

fn with_fields(text: String, fields: &[(&str, &str)]) -> String {
    fields
        .iter()
        .fold(text, |text, (key, value)| doc::set_field(&text, key, value))
}

/// Waits for other `mwp` processes changing this project, so two agents cannot both take a module.
/// The system releases the lock when the process ends, even in a crash.
fn exclusive(mwp: &Path) -> Result<fs::File> {
    let mut hasher = DefaultHasher::new();
    mwp.canonicalize()?.hash(&mut hasher);
    let path = env::temp_dir().join(format!("mwp-{:016x}.lock", hasher.finish()));
    let file = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true) // Windows refuses to lock an append-only handle
        .open(&path)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    file.lock()
        .map_err(|e| format!("cannot lock {}: {e}", path.display()))?;
    Ok(file)
}

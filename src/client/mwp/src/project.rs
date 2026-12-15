//! What every command shares: finding the project, listing its files, dates and IDs.

use std::collections::hash_map::RandomState;
use std::error::Error;
use std::hash::{BuildHasher, Hasher};
use std::path::{Path, PathBuf};
use std::{env, fs};

pub type Result<T = ()> = std::result::Result<T, Box<dyn Error>>;

pub const MANIFEST: &str = "PROJECT.manifest";

/// The project's `mwp/` folder, searched from the current folder upwards.
pub fn find_mwp_dir() -> Result<PathBuf> {
    env::current_dir()?
        .ancestors()
        .map(|dir| dir.join("mwp"))
        .find(|mwp| mwp.join(MANIFEST).is_file())
        .ok_or_else(|| "not inside an MWP project; run `mwp init` in the project folder".into())
}

/// Every file under `dir`, recursively.
pub fn files(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    for entry in fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            found.extend(files(&entry.path())?);
        } else {
            found.push(entry.path());
        }
    }
    Ok(found)
}

/// Today's local date in the given chrono format.
pub fn today(format: &str) -> String {
    chrono::Local::now().format(format).to_string()
}

/// A new `<prefix>-<YYMMDD>-<xxxx>` that no document in `mwp/` mentions.
pub fn new_id(mwp: &Path, prefix: &str) -> Result<String> {
    let mut text = String::new();
    for file in files(mwp)? {
        text.push_str(&file.to_string_lossy());
        if file.extension().is_some_and(|ext| ext == "md") {
            text.push_str(&String::from_utf8_lossy(&fs::read(&file)?));
        }
    }
    let date = today("%y%m%d");
    loop {
        let id = format!("{prefix}-{date}-{}", random_suffix());
        if !text.contains(&id) {
            return Ok(id);
        }
    }
}

const ALPHABET: &[u8; 32] = b"0123456789abcdefghjkmnpqrstvwxyz";

/// Whether `id` is exactly `<prefix>-<YYMMDD>-<xxxx>`.
pub fn is_id(id: &str, prefix: &str) -> bool {
    let Some(rest) = id
        .strip_prefix(prefix)
        .and_then(|rest| rest.strip_prefix('-'))
    else {
        return false;
    };
    rest.split_once('-').is_some_and(|(date, suffix)| {
        date.len() == 6
            && date.bytes().all(|c| c.is_ascii_digit())
            && suffix.len() == 4
            && suffix.bytes().all(|c| ALPHABET.contains(&c))
    })
}

/// The IDs with this prefix cited in `text`, also when a title follows, as in a file name.
pub fn ids_in(text: &str, prefix: &str) -> Vec<String> {
    let length = prefix.len() + "-YYMMDD-xxxx".len();
    text.split(|c: char| !c.is_ascii_alphanumeric() && c != '-')
        .filter(|word| word.len() == length || word.as_bytes().get(length) == Some(&b'-'))
        .map(|word| word[..length].to_string())
        .filter(|id| is_id(id, prefix))
        .collect()
}

pub fn is_date(text: &str) -> bool {
    chrono::NaiveDate::parse_from_str(text, "%Y-%m-%d").is_ok()
}

fn random_suffix() -> String {
    // The standard library seeds RandomState from the system, so no extra crate is needed.
    let mut bits = RandomState::new().build_hasher().finish();
    let mut suffix = String::new();
    for _ in 0..4 {
        suffix.push(ALPHABET[(bits % 32) as usize] as char);
        bits /= 32;
    }
    suffix
}

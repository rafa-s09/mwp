//! The project's documents: modules, SPECs, ADRs and tasks, with their YAML front matter.

use crate::project::{self, Result};
use std::fs;
use std::path::Path;
use yaml_rust2::{Yaml, YamlLoader};

/// Each documents folder and the `kind:` it holds.
const FOLDERS: [(&str, &str); 5] = [
    ("modules", "module"),
    ("specs", "spec"),
    ("decisions", "adr"),
    ("tasks/open", "task"),
    ("tasks/done", "task"),
];

pub struct Doc {
    /// Path from the project root, with `/`.
    pub path: String,
    /// The kind its folder holds, whatever `kind:` says.
    pub kind: &'static str,
    /// Whether it is in `tasks/done/`.
    pub closed: bool,
    pub meta: Yaml,
    pub body: String,
}

pub struct Unreadable {
    pub path: String,
    pub reason: String,
}

/// Every document except the `_template` files, sorted by path within each folder.
pub fn load(mwp: &Path) -> Result<Vec<std::result::Result<Doc, Unreadable>>> {
    let mut docs = Vec::new();
    for (folder, kind) in FOLDERS {
        let dir = mwp.join(folder);
        if !dir.is_dir() {
            continue; // git drops empty folders
        }
        let mut files = project::files(&dir)?;
        files.sort();
        for file in files {
            let name = file.file_name().unwrap_or_default().to_string_lossy();
            if name.starts_with('_') || !name.ends_with(".md") {
                continue;
            }
            let relative = file.strip_prefix(mwp)?.to_string_lossy().replace('\\', "/");
            let path = format!("mwp/{relative}");
            let text = fs::read_to_string(&file).map_err(|e| format!("{path}: {e}"))?;
            docs.push(match parse(&text) {
                Ok((meta, body)) => Ok(Doc {
                    path,
                    kind,
                    closed: folder == "tasks/done",
                    meta,
                    body,
                }),
                Err(reason) => Err(Unreadable { path, reason }),
            });
        }
    }
    Ok(docs)
}

/// Like `load`, for commands that cannot work with an unreadable document.
pub fn load_all(mwp: &Path) -> Result<Vec<Doc>> {
    load(mwp)?
        .into_iter()
        .map(|doc| doc.map_err(|bad| format!("{}: {}", bad.path, bad.reason).into()))
        .collect()
}

fn parse(text: &str) -> std::result::Result<(Yaml, String), String> {
    let text = text.trim_start_matches('\u{feff}').replace("\r\n", "\n");
    let (front, body) = text
        .strip_prefix("---\n")
        .and_then(|rest| rest.split_once("\n---\n"))
        .ok_or("no front matter between `---` lines")?;
    let meta =
        YamlLoader::load_from_str(front).map_err(|e| format!("invalid front matter: {e}"))?;
    match meta.into_iter().next() {
        Some(meta @ Yaml::Hash(_)) => Ok((meta, body.to_string())),
        _ => Err("the front matter has no fields".to_string()),
    }
}

impl Doc {
    /// A field's single value; empty when missing, null or not a single value.
    pub fn get(&self, key: &str) -> String {
        scalar(&self.meta[key])
    }

    /// A list field; a single value counts as a list of one.
    pub fn list(&self, key: &str) -> Vec<String> {
        match &self.meta[key] {
            Yaml::Array(items) => items.iter().map(scalar).collect(),
            value => Some(scalar(value))
                .filter(|v| !v.is_empty())
                .into_iter()
                .collect(),
        }
    }

    pub fn id(&self) -> String {
        self.get("id")
    }

    /// The main heading, without the ID.
    pub fn title(&self) -> &str {
        let heading = self.body.lines().find_map(|line| line.strip_prefix("# "));
        let heading = heading.unwrap_or_default();
        heading
            .split_once(" — ")
            .map_or(heading, |(_, title)| title)
    }

    /// Whether this task keeps its `modules:` locked for other tasks.
    pub fn holds_modules(&self) -> bool {
        self.kind == "task" && matches!(self.get("status").as_str(), "in_progress" | "review")
    }
}

/// Sets a front matter field to a YAML value, keeping the line's comment and every other line.
/// A field the document does not have is added at the end of the front matter.
pub fn set_field(text: &str, key: &str, value: &str) -> String {
    let newline = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut new = String::new();
    let mut done = false;
    for (number, line) in text.split_inclusive('\n').enumerate() {
        if done || number == 0 {
            new.push_str(line);
            continue;
        }
        let field = format!("{key}: {value}");
        if let Some(old) = line
            .strip_prefix(key)
            .and_then(|rest| rest.strip_prefix(':'))
        {
            // Pad to the column where the templates align their comments.
            let line = match comment(old) {
                "" => field.trim_end().to_string(),
                comment => format!("{field:<23} {comment}"),
            };
            new.push_str(&line);
            new.push_str(newline);
            done = true;
        } else {
            if line.trim_end() == "---" {
                new.push_str(field.trim_end());
                new.push_str(newline);
                done = true;
            }
            new.push_str(line);
        }
    }
    new
}

/// The `# ...` after a one-line YAML value, skipping any `#` inside quotes.
fn comment(value: &str) -> &str {
    let mut quote = None;
    let mut previous = ' ';
    for (at, c) in value.char_indices() {
        match quote {
            Some(q) if c == q && !(q == '"' && previous == '\\') => quote = None,
            Some(_) => {}
            None if c == '"' || c == '\'' => quote = Some(c),
            None if c == '#' && previous.is_whitespace() => return value[at..].trim_end(),
            None => {}
        }
        // An escaped backslash does not escape what follows it.
        previous = if previous == '\\' && c == '\\' {
            ' '
        } else {
            c
        };
    }
    ""
}

fn scalar(value: &Yaml) -> String {
    match value {
        Yaml::String(s) | Yaml::Real(s) => s.trim().to_string(),
        Yaml::Integer(n) => n.to_string(),
        Yaml::Boolean(b) => b.to_string(),
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn front_matter_accepts_crlf_comments_and_both_list_styles() {
        let text = "---\r\nid: \"a\"  # note\r\nplan_approved:\r\nreads: [b, c]\r\nspecs:\r\n  - d\r\n---\r\n# a — T\r\n";
        let (meta, body) = parse(text).unwrap();
        let doc = Doc {
            path: String::new(),
            kind: "task",
            closed: false,
            meta,
            body,
        };
        assert_eq!(doc.id(), "a");
        assert_eq!(doc.get("plan_approved"), "");
        assert_eq!(doc.list("reads"), ["b", "c"]);
        assert_eq!(doc.list("specs"), ["d"]);
        assert!(doc.list("missing").is_empty());
        assert_eq!(doc.title(), "T");
        assert!(parse("# no front matter").is_err());
    }

    #[test]
    fn set_field_changes_only_its_line() {
        let text = "---\nstatus: open            # a | b\nwhy: \"see #1\" # note\nsize: S\n---\nstatus: body\n";
        assert_eq!(
            set_field(text, "status", "review"),
            text.replace("status: open            #", "status: review          #")
        );
        assert!(set_field(text, "why", "").contains("\nwhy:                    # note\n"));
        assert!(
            set_field(text, "why", "\"a # b\"").contains("\nwhy: \"a # b\"            # note\n")
        );
        assert!(set_field(text, "size", "XL").contains("\nsize: XL\n---\n"));
        assert!(set_field(text, "new", "1").contains("\nsize: S\nnew: 1\n---\nstatus: body\n"));
        let crlf = text.replace('\n', "\r\n");
        assert_eq!(set_field(&crlf, "new", "1").matches("\r\n").count(), 7);
    }
}

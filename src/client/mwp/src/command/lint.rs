use super::map;
use crate::doc::{self, Doc};
use crate::project::{self, MANIFEST, Result};
use serde_json::json;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

#[derive(clap::Args)]
pub struct Args {
    /// Print JSON
    #[arg(long)]
    json: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum Level {
    Error,
    Warning,
}
use Level::{Error, Warning};

impl Level {
    fn name(self) -> &'static str {
        if self == Error { "error" } else { "warning" }
    }
}

struct Problem {
    level: Level,
    path: String,
    message: String,
}

#[derive(Default)]
struct Report(Vec<Problem>);

impl Report {
    fn add(&mut self, level: Level, path: &str, message: impl Into<String>) {
        self.0.push(Problem {
            level,
            path: path.to_string(),
            message: message.into(),
        });
    }
}

pub fn run(args: Args) -> Result {
    let mwp = project::find_mwp_dir()?;
    let mut report = Report::default();
    let mut docs = Vec::new();
    for doc in doc::load(&mwp)? {
        match doc {
            Ok(doc) => docs.push(doc),
            Err(bad) => report.add(Error, &bad.path, bad.reason),
        }
    }

    check_root_files(&mwp, &docs, &mut report);
    check_ids(&docs, &mut report);
    check_references(&docs, &mut report);
    check_locks(&docs, &mut report);
    for doc in &docs {
        check_fields(doc, &mut report);
        check_placeholders(&doc.path, &doc.body, &mut report);
        match doc.kind {
            "module" => check_paths(&mwp, doc, &mut report),
            "task" => check_task(doc, &docs, &mut report),
            _ => {}
        }
    }

    let errors = report
        .0
        .iter()
        .filter(|problem| problem.level == Error)
        .count();
    let warnings = report.0.len() - errors;
    if args.json {
        let problems: Vec<_> = report
            .0
            .iter()
            .map(|p| json!({ "level": p.level.name(), "path": p.path, "message": p.message }))
            .collect();
        let output = json!({ "errors": errors, "warnings": warnings, "problems": problems });
        println!("{output:#}");
    } else {
        for p in &report.0 {
            println!("{}: {}: {}", p.level.name(), p.path, p.message);
        }
        println!("{errors} error(s), {warnings} warning(s)");
    }
    if errors > 0 {
        Err("lint failed".into())
    } else {
        Ok(())
    }
}

fn check_root_files(mwp: &Path, docs: &[Doc], report: &mut Report) {
    for name in ["constitution.md", "PROJECT.md", "glossary.md", MANIFEST] {
        let path = format!("mwp/{name}");
        let text = match fs::read_to_string(mwp.join(name)) {
            Ok(text) => text,
            Err(e) => {
                report.add(Error, &path, e.to_string());
                continue;
            }
        };
        check_placeholders(&path, &text, report);
        if name == MANIFEST {
            match serde_json::from_str::<serde_json::Value>(&text) {
                Ok(manifest) if manifest["format"] == "mwp" => {}
                Ok(_) => report.add(Error, &path, "`format` must be \"mwp\""),
                Err(e) => report.add(Error, &path, format!("invalid JSON: {e}")),
            }
        }
    }
    match map::updated(mwp, docs) {
        Ok(None) => {}
        Ok(Some(_)) => report.add(Error, "mwp/map.md", "out of date; run `mwp map --write`"),
        Err(e) => report.add(
            Error,
            "mwp/map.md",
            e.to_string().replace("mwp/map.md: ", ""),
        ),
    }
}

/// `{{...}}` left to fill in. Only a warning: a document may show real template syntax.
fn check_placeholders(path: &str, text: &str, report: &mut Report) {
    let lines: Vec<&str> = text
        .lines()
        // The constitution's own instruction to replace the `{{placeholders}}`.
        .filter(|line| !line.contains("{{placeholders}}"))
        .filter(|line| {
            line.split_once("{{")
                .is_some_and(|(_, rest)| rest.contains("}}"))
        })
        .collect();
    if let Some(first) = lines.first() {
        let first: String = first.trim().chars().take(50).collect();
        let message = format!(
            "{} line(s) still to fill in, the first: {first}",
            lines.len()
        );
        report.add(Warning, path, message);
    }
}

fn check_ids(docs: &[Doc], report: &mut Report) {
    let mut seen: HashMap<String, &str> = HashMap::new();
    for doc in docs {
        let id = doc.id();
        let file = doc
            .path
            .rsplit('/')
            .next()
            .unwrap_or_default()
            .trim_end_matches(".md");
        let (valid, named) = if doc.kind == "module" {
            let kebab = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
            (!id.is_empty() && id.chars().all(kebab), file == id)
        } else {
            let prefix = match doc.kind {
                "spec" => "SP",
                "adr" => "ADR",
                _ => "Task",
            };
            let rest = file.strip_prefix(&id);
            let named = rest.is_some_and(|rest| rest.is_empty() || rest.starts_with('-'));
            (project::is_id(&id, prefix), named)
        };
        if !valid {
            report.add(Error, &doc.path, format!("invalid `id`: \"{id}\""));
            continue;
        }
        if !named {
            report.add(
                Error,
                &doc.path,
                format!("the file name does not match the id {id}"),
            );
        }
        if let Some(other) = seen.insert(id.clone(), &doc.path) {
            report.add(
                Error,
                &doc.path,
                format!("id {id} is already used by {other}"),
            );
        }
    }

    let mut seen: HashMap<String, &str> = HashMap::new();
    for module in docs.iter().filter(|doc| doc.kind == "module") {
        for id in registered_tests(module) {
            if let Some(other) = seen.insert(id.clone(), &module.path) {
                let message = format!("{id} is already registered in {other}");
                report.add(Error, &module.path, message);
            }
        }
    }
}

/// The TEST IDs in the first column of a module's `## Tests` table.
fn registered_tests(module: &Doc) -> Vec<String> {
    section(&module.body, "Tests")
        .lines()
        .filter_map(|line| line.trim().strip_prefix('|')?.split('|').next())
        .map(|cell| cell.trim().trim_matches('`').to_string())
        .filter(|id| project::is_id(id, "TEST"))
        .collect()
}

type Choices = &'static [(&'static str, &'static [&'static str])];

fn check_fields(doc: &Doc, report: &mut Report) {
    let (choices, lists, dates): (Choices, &[&str], &[&str]) = match doc.kind {
        "module" => (
            &[("type", &["domain", "ui", "api", "infra", "lib"])],
            &["code", "tests", "specs", "depends_on"],
            &["updated"],
        ),
        "spec" => (
            &[
                ("lifetime", &["durable", "transient"]),
                ("status", &["active", "incorporated", "archived"]),
            ],
            &[],
            &["created", "updated"],
        ),
        "adr" => (
            &[(
                "status",
                &[
                    "proposed",
                    "accepted",
                    "rejected",
                    "superseded",
                    "deprecated",
                ],
            )],
            &["modules", "supersedes"],
            &["date"],
        ),
        _ => (
            &[
                (
                    "status",
                    &[
                        "open",
                        "in_progress",
                        "blocked",
                        "review",
                        "done",
                        "replanned",
                    ],
                ),
                ("size", &["XS", "S", "M", "L", "XL"]),
            ],
            &[
                "modules",
                "reads",
                "specs",
                "decisions",
                "refs",
                "depends_on",
                "modifies_tests",
                "external",
            ],
            &[],
        ),
    };
    if doc.get("kind") != doc.kind {
        report.add(
            Error,
            &doc.path,
            format!("`kind` must be {} in this folder", doc.kind),
        );
    }
    for (key, values) in choices {
        if !values.contains(&doc.get(key).as_str()) {
            let message = format!("`{key}` must be one of: {}", values.join(", "));
            report.add(Error, &doc.path, message);
        }
    }
    for key in lists {
        let value = &doc.meta[*key];
        if !(value.is_array() || value.is_null() || value.is_badvalue()) {
            report.add(
                Error,
                &doc.path,
                format!("`{key}` must be a list, like [a, b]"),
            );
        }
    }
    for key in dates {
        if !project::is_date(&doc.get(key)) {
            report.add(
                Error,
                &doc.path,
                format!("`{key}` must be a date, like 2026-12-15"),
            );
        }
    }
    if doc.kind == "module" && doc.get("summary").is_empty() {
        report.add(Error, &doc.path, "`summary` is empty");
    }
    if doc.kind == "adr" && doc.get("status") == "superseded" && doc.get("superseded_by").is_empty()
    {
        report.add(Error, &doc.path, "a superseded ADR needs `superseded_by`");
    }
}

fn check_references(docs: &[Doc], report: &mut Report) {
    let known: HashSet<(&str, String)> = docs.iter().map(|doc| (doc.kind, doc.id())).collect();
    let modules = docs.iter().filter(|doc| doc.kind == "module");
    let tests: HashSet<String> = modules.flat_map(registered_tests).collect();

    for doc in docs {
        // A closed task can no longer be edited, so what it cites may be gone.
        let existing = if doc.closed { Warning } else { Error };
        let fields: &[(&str, &str, Level)] = match doc.kind {
            "module" => &[("specs", "spec", Error), ("depends_on", "module", Error)],
            "adr" => &[
                ("modules", "module", Warning),
                ("supersedes", "adr", Error),
                ("superseded_by", "adr", Error),
            ],
            "spec" if doc.get("lifetime") == "transient" => &[("owner", "task", Error)],
            "spec" => &[("owner", "module", Error)],
            _ => &[
                // Only warnings: the task may be the one that creates them.
                ("modules", "module", Warning),
                ("specs", "spec", Warning),
                ("decisions", "adr", Warning),
                ("reads", "module", existing),
                ("refs", "task", existing),
                ("depends_on", "task", existing),
            ],
        };
        let mut reported = HashSet::new();
        for (key, kind, level) in fields {
            for id in doc.list(key) {
                if !known.contains(&(*kind, id.clone())) {
                    let message = format!("`{key}` cites {id}, which does not exist");
                    report.add(*level, &doc.path, message);
                    reported.insert(id);
                }
            }
        }
        for id in doc.list("modifies_tests") {
            if !tests.contains(&id) {
                let message = format!("`modifies_tests` cites {id}, which no module registers");
                report.add(existing, &doc.path, message);
            }
        }
        for (kind, prefix) in [("task", "Task"), ("spec", "SP"), ("adr", "ADR")] {
            for id in project::ids_in(&doc.body, prefix) {
                if !known.contains(&(kind, id.clone())) && reported.insert(id.clone()) {
                    let message = format!("the text cites {id}, which does not exist");
                    report.add(Warning, &doc.path, message);
                }
            }
        }
    }
}

fn check_locks(docs: &[Doc], report: &mut Report) {
    let mut holders: HashMap<String, String> = HashMap::new();
    for task in docs.iter().filter(|doc| doc.holds_modules()) {
        for module in task.list("modules").into_iter().collect::<HashSet<_>>() {
            if let Some(other) = holders.insert(module.clone(), task.id()) {
                let message = format!("module {module} is also held by {other}");
                report.add(Error, &task.path, message);
            }
        }
    }
}

fn check_paths(mwp: &Path, module: &Doc, report: &mut Report) {
    for key in ["code", "tests"] {
        for path in module.list(key) {
            // For a pattern like src/orders/**, check the folder before the first wildcard.
            let is_fixed = |part: &&str| !part.contains(['*', '?', '[']);
            let fixed: Vec<&str> = path.split('/').take_while(is_fixed).collect();
            if !mwp.join("..").join(fixed.join("/")).exists() {
                let message = format!("`{key}` path {path} does not exist");
                report.add(Warning, &module.path, message);
            }
        }
    }
}

fn check_task(task: &Doc, docs: &[Doc], report: &mut Report) {
    let status = task.get("status");
    let finished = matches!(status.as_str(), "done" | "replanned");
    if finished != task.closed {
        let folder = if finished {
            "tasks/done/"
        } else {
            "tasks/open/"
        };
        let message = format!("a task with status {status} belongs in {folder}");
        report.add(Error, &task.path, message);
    }
    if status == "blocked" && task.get("blocked_reason").is_empty() {
        report.add(Error, &task.path, "a blocked task needs `blocked_reason`");
    }
    if matches!(status.as_str(), "in_progress" | "review" | "done") {
        for id in task.list("depends_on") {
            let pending =
                |doc: &Doc| doc.kind == "task" && doc.id() == id && doc.get("status") != "done";
            if docs.iter().any(pending) {
                let message = format!("started before {id}, in `depends_on`, was done");
                report.add(Error, &task.path, message);
            }
        }
    }
    if finished {
        for message in closing_problems(task, docs, &status) {
            report.add(Error, &task.path, message);
        }
    }
}

/// What stops a task from being closed with this status.
pub fn closing_problems(task: &Doc, docs: &[Doc], status: &str) -> Vec<String> {
    let mut problems = Vec::new();
    for spec in docs
        .iter()
        .filter(|doc| doc.kind == "spec" && doc.get("owner") == task.id())
    {
        if spec.get("lifetime") == "transient" && spec.get("status") == "active" {
            let id = spec.id();
            problems.push(format!(
                "its SPEC {id} is active: set it to incorporated or archived"
            ));
        }
    }
    let planned = matches!(task.get("size").as_str(), "L" | "XL");
    if status == "done" && planned && task.get("plan_approved").is_empty() {
        problems.push("a size L or XL task needs `plan_approved`, set by a person".to_string());
    }

    let closure = without_comments(section(&task.body, "Closure"));
    let evidence = closure_field(&closure, "Acceptance evidence");
    let criteria: Vec<&str> = section(&task.body, "Acceptance criteria")
        .lines()
        .filter_map(|line| line.trim_start().strip_prefix("- ["))
        .collect();
    if criteria.is_empty() {
        problems.push("no acceptance criteria".to_string());
    }
    for criterion in criteria {
        let id = criterion
            .split_whitespace()
            .find(|word| word.starts_with("AC-"));
        let Some(id) = id else {
            problems.push("a criterion has no AC-N".to_string());
            continue;
        };
        match criterion.chars().next() {
            Some('x' | 'X') if has_word(evidence, id) => {}
            Some('x' | 'X') => {
                problems.push(format!("{id} has no line in the acceptance evidence"));
            }
            Some('-') if status == "replanned" => {}
            _ => problems.push(format!("{id} is not met")),
        }
    }
    let required = if status == "replanned" {
        "Replanning"
    } else {
        "Done"
    };
    if closure_field(&closure, required).is_empty() {
        problems.push(format!("`{required}` is empty in the closure"));
    }
    problems
}

/// The text under `## <heading>`, up to the next heading of the same level.
fn section<'a>(body: &'a str, heading: &str) -> &'a str {
    let mut start = None;
    let mut at = 0;
    for line in body.split_inclusive('\n') {
        if let Some(name) = line.strip_prefix("## ") {
            if let Some(start) = start {
                return &body[start..at];
            }
            if name.trim() == heading {
                start = Some(at + line.len());
            }
        }
        at += line.len();
    }
    start.map_or("", |start| &body[start..])
}

/// The text after `**<label>:**`, up to the next `- **` item.
fn closure_field<'a>(closure: &'a str, label: &str) -> &'a str {
    let Some((_, rest)) = closure.split_once(&format!("**{label}:**")) else {
        return "";
    };
    rest.split("\n- **").next().unwrap_or_default().trim()
}

fn without_comments(text: &str) -> String {
    let mut clean = String::new();
    let mut rest = text;
    while let Some((before, comment)) = rest.split_once("<!--") {
        clean.push_str(before);
        rest = comment.split_once("-->").map_or("", |(_, after)| after);
    }
    clean + rest
}

/// Whole words only: `AC-1` is not in `AC-10`.
fn has_word(text: &str, word: &str) -> bool {
    text.split(|c: char| !c.is_ascii_alphanumeric() && c != '-')
        .any(|part| part == word)
}

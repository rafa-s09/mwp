use crate::doc::{self, Doc};
use crate::project::{self, Result};
use serde_json::json;

#[derive(clap::Args)]
pub struct Args {
    /// The task's ID, like Task-261215-k7m3
    id: String,
    /// Print JSON
    #[arg(long)]
    json: bool,
}

/// A document to read, and the task field or rule that brings it in.
struct Item<'a> {
    why: &'a str,
    id: String,
    doc: Option<&'a Doc>,
}

pub fn run(args: Args) -> Result {
    let docs = doc::load_all(&project::find_mwp_dir()?)?;
    let find = |kind: &str, id: &str| docs.iter().find(|doc| doc.kind == kind && doc.id() == id);
    let task = find("task", &args.id).ok_or_else(|| format!("task {} not found", args.id))?;

    let mut cited = Vec::new();
    for (why, kind) in [
        ("modules", "module"),
        ("reads", "module"),
        ("specs", "spec"),
        ("decisions", "adr"),
        ("refs", "task"),
    ] {
        for id in task.list(why) {
            cited.push(Item {
                why,
                doc: find(kind, &id),
                id,
            });
        }
    }
    let related = related(task, &docs, &cited);
    let (found, missing): (Vec<_>, Vec<_>) = cited.into_iter().partition(|item| item.doc.is_some());

    if args.json {
        let output = json!({
            "task": {
                "id": args.id,
                "status": task.get("status"),
                "size": task.get("size"),
                "path": task.path,
            },
            "always": ["mwp/constitution.md", "mwp/PROJECT.md"],
            "read": to_json(&found),
            "read_if_touched": to_json(&related),
            "missing": to_json(&missing),
        });
        println!("{output:#}");
        return Ok(());
    }

    println!(
        "{} — {} ({}, {})",
        args.id,
        task.title(),
        task.get("size"),
        task.get("status")
    );
    println!(
        "\nRead:\n  mwp/constitution.md\n  mwp/PROJECT.md\n  {}",
        task.path
    );
    print_items(&found);
    if !related.is_empty() {
        println!("\nRead if the task touches what it covers:");
        print_items(&related);
    }
    if !missing.is_empty() {
        println!("\nMISSING (stop and ask, unless the task says it creates it):");
        for item in &missing {
            println!("  {} (in {}:)", item.id, item.why);
        }
    }
    Ok(())
}

/// What applies to the task's modules without being cited. The agent judges by the title.
fn related<'a>(task: &Doc, docs: &'a [Doc], cited: &[Item]) -> Vec<Item<'a>> {
    let mut modules = task.list("modules");
    modules.extend(task.list("reads"));
    let module_specs: Vec<String> = docs
        .iter()
        .filter(|doc| doc.kind == "module" && modules.contains(&doc.id()))
        .flat_map(|module| module.list("specs"))
        .collect();

    let mut related = Vec::new();
    for doc in docs {
        let id = doc.id();
        let status = doc.get("status");
        let why = match doc.kind {
            "spec" if status == "active" && doc.get("lifetime") == "durable" => {
                (module_specs.contains(&id) || modules.contains(&doc.get("owner")))
                    .then_some("SPEC of a module")
            }
            "adr" if status == "accepted" => {
                let governed = doc.list("modules");
                if governed.is_empty() {
                    Some("project-wide ADR")
                } else {
                    governed
                        .iter()
                        .any(|module| modules.contains(module))
                        .then_some("ADR of a module")
                }
            }
            _ => None,
        };
        if let Some(why) = why
            && !cited.iter().any(|item| item.id == id)
        {
            related.push(Item {
                why,
                id,
                doc: Some(doc),
            });
        }
    }
    related
}

fn to_json(items: &[Item]) -> Vec<serde_json::Value> {
    items
        .iter()
        .map(|item| {
            json!({
                "why": item.why,
                "id": item.id,
                "path": item.doc.map(|doc| &doc.path),
                "title": item.doc.map(|doc| doc.title()),
            })
        })
        .collect()
}

fn print_items(items: &[Item]) {
    for item in items {
        if let Some(doc) = item.doc {
            println!("  {}  [{}] {}", doc.path, item.why, doc.title());
        }
    }
}

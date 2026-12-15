use crate::doc;
use crate::project::{self, Result};
use serde_json::json;

#[derive(clap::Args)]
pub struct Args {
    /// Print JSON
    #[arg(long)]
    json: bool,
}

pub fn run(args: Args) -> Result {
    let docs = doc::load_all(&project::find_mwp_dir()?)?;
    let mut locks = Vec::new();
    for task in docs.iter().filter(|doc| doc.holds_modules()) {
        for module in task.list("modules") {
            locks.push((module, task));
        }
    }
    locks.sort_by(|a, b| a.0.cmp(&b.0));

    if args.json {
        let locks: Vec<_> = locks
            .iter()
            .map(|(module, task)| {
                json!({
                    "module": module,
                    "task": task.id(),
                    "status": task.get("status"),
                    "path": task.path,
                })
            })
            .collect();
        println!("{:#}", json!(locks));
    } else if locks.is_empty() {
        println!("no module is held");
    } else {
        for (module, task) in locks {
            println!(
                "{module}  {} ({}) {}",
                task.id(),
                task.get("status"),
                task.title()
            );
        }
    }
    Ok(())
}

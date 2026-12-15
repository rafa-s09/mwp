use crate::project::Result;
use crate::task::Change;

#[derive(clap::Args)]
pub struct Args {
    /// The task's ID, like Task-261215-k7m3
    id: String,
}

pub fn run(args: Args) -> Result {
    let change = Change::begin(&args.id, &["open", "blocked", "review"])?;
    let task = change.task();

    let mut problems = Vec::new();
    for id in task.list("depends_on") {
        let dependency = change
            .docs()
            .iter()
            .find(|doc| doc.kind == "task" && doc.id() == id);
        match dependency.map(|doc| doc.get("status")) {
            Some(status) if status == "done" => {}
            Some(status) => problems.push(format!("it depends on {id}, which is {status}")),
            None => problems.push(format!("it depends on {id}, which does not exist")),
        }
    }
    let modules = task.list("modules");
    for other in change.docs() {
        if other.holds_modules() && other.id() != args.id {
            for module in other.list("modules") {
                if modules.contains(&module) {
                    problems.push(format!("module {module} is held by {}", other.id()));
                }
            }
        }
    }
    if !problems.is_empty() {
        return Err(format!("cannot start {}: {}", args.id, problems.join("; ")).into());
    }

    let mut fields = vec![("status", "in_progress")];
    if !task.get("blocked_reason").is_empty() {
        fields.push(("blocked_reason", ""));
    }
    change.save(&fields)?;
    println!("{} is in_progress", args.id);
    if !modules.is_empty() {
        println!("modules held: {}", modules.join(", "));
    }
    Ok(())
}

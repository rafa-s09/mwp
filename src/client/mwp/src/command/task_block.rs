use crate::project::Result;
use crate::task::Change;

#[derive(clap::Args)]
pub struct Args {
    /// The task's ID, like Task-261215-k7m3
    id: String,
    /// What stops the task, in one line
    reason: String,
}

pub fn run(args: Args) -> Result {
    let reason = args.reason.trim();
    if reason.is_empty() || reason.contains(char::is_control) {
        return Err("the reason must be one non-empty line".into());
    }
    let change = Change::begin(&args.id, &["open", "in_progress", "review"])?;
    // A JSON string is also a valid YAML string, whatever characters it has.
    let reason = serde_json::to_string(reason)?;
    change.save(&[("status", "blocked"), ("blocked_reason", &reason)])?;
    println!("{} is blocked; its modules are free", args.id);
    Ok(())
}

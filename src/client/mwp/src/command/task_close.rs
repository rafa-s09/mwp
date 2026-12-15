use super::lint;
use crate::project::Result;
use crate::task::Change;

#[derive(clap::Args)]
pub struct Args {
    /// The task's ID, like Task-261215-k7m3
    id: String,
    /// Close a task whose plan failed, after a person agreed to replan
    #[arg(long)]
    replanned: bool,
}

pub fn run(args: Args) -> Result {
    let (status, from): (_, &[&str]) = if args.replanned {
        ("replanned", &["in_progress", "review", "blocked"])
    } else {
        ("done", &["in_progress", "review"])
    };
    let change = Change::begin(&args.id, from)?;
    let problems = lint::closing_problems(change.task(), change.docs(), status);
    if !problems.is_empty() {
        return Err(format!("cannot close {}:\n  - {}", args.id, problems.join("\n  - ")).into());
    }
    let path = change.close(status)?;
    println!("{} is {status}: {path}", args.id);
    Ok(())
}

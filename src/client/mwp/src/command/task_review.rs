use crate::project::Result;
use crate::task::Change;

#[derive(clap::Args)]
pub struct Args {
    /// The task's ID, like Task-261215-k7m3
    id: String,
}

pub fn run(args: Args) -> Result {
    let change = Change::begin(&args.id, &["in_progress"])?;
    change.save(&[("status", "review")])?;
    println!(
        "{} is in review; its modules stay held until a person answers",
        args.id
    );
    Ok(())
}

use crate::project::{self, Result};
use clap::ValueEnum;

#[derive(clap::Args)]
pub struct Args {
    /// What the ID is for
    #[arg(ignore_case = true)]
    prefix: Prefix,
}

#[derive(Clone, Copy, ValueEnum)]
enum Prefix {
    #[value(name = "Task")]
    Task,
    #[value(name = "SP")]
    Spec,
    #[value(name = "ADR")]
    Adr,
    #[value(name = "TEST")]
    Test,
}

pub fn run(args: Args) -> Result {
    let prefix = match args.prefix {
        Prefix::Task => "Task",
        Prefix::Spec => "SP",
        Prefix::Adr => "ADR",
        Prefix::Test => "TEST",
    };
    println!("{}", project::new_id(&project::find_mwp_dir()?, prefix)?);
    Ok(())
}

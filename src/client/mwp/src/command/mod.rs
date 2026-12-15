//! One file per command. `help` comes from clap, built from the comments on each command.

mod context;
mod init;
mod lint;
mod locks;
mod map;
mod next;
mod task_block;
mod task_close;
mod task_new;
mod task_review;
mod task_start;

use crate::project::Result;
use clap::{Parser, Subcommand};

/// Module Work Plan: context management and task execution for AI agents
#[derive(Parser)]
#[command(name = "mwp", version)]
pub struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Create the MWP structure in the current folder
    Init(init::Args),
    /// Generate an unused ID
    Next(next::Args),
    /// List what to read for a task, and what is missing
    Context(context::Args),
    /// Show the modules held by tasks in this copy of the project
    Locks(locks::Args),
    /// Generate or check the module table in mwp/map.md
    Map(map::Args),
    /// Check IDs, fields, references, locks, closures and the map
    Lint(lint::Args),
    /// Create and manage tasks
    #[command(subcommand)]
    Task(Task),
}

#[derive(Subcommand)]
enum Task {
    /// Create a task in mwp/tasks/open/
    New(task_new::Args),
    /// Start or resume a task, if its modules are free and its dependencies are done
    Start(task_start::Args),
    /// Stop a task and free its modules
    Block(task_block::Args),
    /// Wait for a person to verify a manual criterion
    Review(task_review::Args),
    /// Check the closure and move the task to mwp/tasks/done/
    Close(task_close::Args),
}

pub fn run(cli: Cli) -> Result {
    match cli.command {
        Command::Init(args) => init::run(args),
        Command::Next(args) => next::run(args),
        Command::Context(args) => context::run(args),
        Command::Map(args) => map::run(args),
        Command::Lint(args) => lint::run(args),
        Command::Locks(args) => locks::run(args),
        Command::Task(Task::New(args)) => task_new::run(args),
        Command::Task(Task::Start(args)) => task_start::run(args),
        Command::Task(Task::Block(args)) => task_block::run(args),
        Command::Task(Task::Review(args)) => task_review::run(args),
        Command::Task(Task::Close(args)) => task_close::run(args),
    }
}

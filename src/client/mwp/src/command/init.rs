use crate::project::{self, MANIFEST, Result};
use clap::ValueEnum;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::{env, fs};

#[derive(clap::Args)]
pub struct Args {
    /// Project name [default: the current folder's name]
    #[arg(long)]
    name: Option<String>,
    /// Agents that will use the project, like claude,codex [default: skills for all of them]
    #[arg(long, value_delimiter = ',', ignore_case = true)]
    agent: Vec<Agent>,
}

#[derive(Clone, Copy, ValueEnum)]
enum Agent {
    Claude,
    Codex,
    Cursor,
    Copilot,
    /// Any agent that follows the Agent Skills standard
    Other,
}

impl Agent {
    /// Where the agent looks for a project's skills.
    fn skills_dir(self) -> &'static str {
        match self {
            Agent::Claude => ".claude/skills",
            Agent::Codex | Agent::Cursor | Agent::Copilot | Agent::Other => ".agents/skills",
        }
    }
}

pub fn run(args: Args) -> Result {
    let root = env::current_dir()?;
    if root.join("mwp").join(MANIFEST).exists() {
        return Err("this folder already has an MWP project".into());
    }
    let name = match args.name {
        Some(name) => name,
        None => root
            .file_name()
            .ok_or("cannot take the project name from this folder; use --name")?
            .to_string_lossy()
            .into_owned(),
    };
    if name.trim().is_empty() || name.contains(char::is_control) {
        return Err("the project name must be one non-empty line".into());
    }

    let template = installed("templates")?.join("default");
    let skills = installed("skills")?;
    let mut agents = args.agent;
    if agents.is_empty() {
        agents = Agent::value_variants().to_vec();
    }
    let mut skills_dirs: Vec<&str> = agents.iter().map(|agent| agent.skills_dir()).collect();
    skills_dirs.sort();
    skills_dirs.dedup();

    // Each file to create: its source and its path in the project.
    let mut files: Vec<(PathBuf, PathBuf)> = Vec::new();
    for dir in skills_dirs {
        for file in project::files(&skills)? {
            let target = Path::new(dir).join(file.strip_prefix(&skills)?);
            files.push((file, target));
        }
    }
    for file in project::files(&template)? {
        let target = file.strip_prefix(&template)?.to_path_buf();
        files.push((file, target));
    }
    // The manifest marks the project as created, so it goes last: a failed init can be run again.
    files.sort_by_key(|(_, target)| target.ends_with(MANIFEST));

    let had_instructions = root.join("AGENTS.md").exists();
    let repository = repository_url();
    for (file, relative) in files {
        let target = root.join(&relative);
        let shown = relative.to_string_lossy().replace('\\', "/");
        if target.exists() {
            println!("kept     {shown} (already exists)");
            continue;
        }
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }
        if file.starts_with(&template) && is_filled(&relative) {
            let text = fs::read_to_string(&file)?;
            fs::write(&target, fill(&text, &relative, &name, &repository))?;
        } else {
            fs::copy(&file, &target)?;
        }
        println!("created  {shown}");
    }

    println!("\nNext:");
    println!("- replace the {{{{placeholders}}}} in mwp/PROJECT.md and mwp/constitution.md");
    if had_instructions {
        println!("- AGENTS.md was kept: tell agents in it to read mwp/constitution.md first");
    }
    for file in hiding_agents_md(&root) {
        println!(
            "- {file} may keep its agent from reading AGENTS.md: add an @AGENTS.md import to it"
        );
    }
    Ok(())
}

/// A folder the build puts next to the executable.
fn installed(name: &str) -> Result<PathBuf> {
    let exe = env::current_exe()?;
    let dir = exe.with_file_name(name);
    if !dir.is_dir() {
        let dir = dir.display();
        return Err(format!("{dir} not found; keep `{name}` next to the executable").into());
    }
    Ok(dir)
}

/// Instruction files that some agents read instead of AGENTS.md, and that do not import it.
fn hiding_agents_md(root: &Path) -> Vec<&'static str> {
    ["CLAUDE.md", ".claude/CLAUDE.md", "GEMINI.md"]
        .into_iter()
        .filter(|file| {
            fs::read_to_string(root.join(file)).is_ok_and(|text| !text.contains("AGENTS.md"))
        })
        .collect()
}

/// Files that start with `_` are templates themselves: their placeholders must stay.
fn is_filled(file: &Path) -> bool {
    let template = file
        .file_name()
        .is_some_and(|name| name.to_string_lossy().starts_with('_'));
    !template
        && file
            .extension()
            .is_some_and(|ext| ext == "md" || ext == "manifest")
}

fn fill(text: &str, file: &Path, name: &str, repository: &str) -> String {
    let json = file.ends_with(MANIFEST);
    let value = |v: &str| {
        if json {
            v.replace('\\', "\\\\").replace('"', "\\\"")
        } else {
            v.to_string()
        }
    };
    text.replace("{{YYYY-MM-DD}}", &project::today("%Y-%m-%d"))
        .replace(
            "{{Repository URL, or empty if there is none}}",
            &value(repository),
        )
        .replace("{{Project name}}", &value(name))
}

/// The `origin` remote, or empty when there is no git, repository or remote.
fn repository_url() -> String {
    match Command::new("git")
        .args(["remote", "get-url", "origin"])
        .output()
    {
        Ok(output) if output.status.success() => {
            without_credentials(String::from_utf8_lossy(&output.stdout).trim())
        }
        _ => String::new(),
    }
}

/// Drops `user:token@` from an HTTP URL: the manifest is committed.
fn without_credentials(url: &str) -> String {
    if let Some((scheme, rest)) = url.split_once("://")
        && scheme.starts_with("http")
    {
        let (host, path) = rest.split_once('/').unwrap_or((rest, ""));
        if let Some((_, host)) = host.rsplit_once('@') {
            return format!("{scheme}://{host}/{path}");
        }
    }
    url.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn credentials_never_reach_the_manifest() {
        assert_eq!(
            without_credentials("https://me:tok@host.com/a/b.git"),
            "https://host.com/a/b.git"
        );
        assert_eq!(
            without_credentials("https://host.com/a/b.git"),
            "https://host.com/a/b.git"
        );
        assert_eq!(
            without_credentials("git@host.com:a/b.git"),
            "git@host.com:a/b.git"
        );
    }
}

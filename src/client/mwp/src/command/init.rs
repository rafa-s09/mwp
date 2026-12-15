use crate::project::{self, MANIFEST, Result};
use std::path::Path;
use std::process::Command;
use std::{env, fs};

#[derive(clap::Args)]
pub struct Args {
    /// Project name [default: the current folder's name]
    #[arg(long)]
    name: Option<String>,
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

    let template = env::current_exe()?
        .parent()
        .ok_or("cannot find the executable's folder")?
        .join("templates")
        .join("default");
    if !template.join("mwp").join(MANIFEST).is_file() {
        return Err(format!(
            "template not found in {}; keep the `templates` folder next to the executable",
            template.display()
        )
        .into());
    }

    let repository = repository_url();
    let mut files = project::files(&template)?;
    // The manifest marks the project as created, so it goes last: a failed init can be run again.
    files.sort_by_key(|file| file.ends_with(MANIFEST));
    for file in files {
        let relative = file.strip_prefix(&template)?;
        let target = root.join(relative);
        if target.exists() {
            println!("kept     {} (already exists)", relative.display());
            continue;
        }
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }
        if is_filled(relative) {
            fs::write(
                &target,
                fill(&fs::read_to_string(&file)?, relative, &name, &repository),
            )?;
        } else {
            fs::copy(&file, &target)?;
        }
        println!("created  {}", relative.display());
    }
    println!("\nNext: replace the {{{{placeholders}}}} in mwp/PROJECT.md and mwp/constitution.md.");
    Ok(())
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

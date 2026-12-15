use crate::doc;
use crate::project::{self, Result};
use clap::ValueEnum;
use std::fs;
use std::io::Write;

#[derive(clap::Args)]
pub struct Args {
    /// Short title, like "Checkout total"
    title: String,
    /// Work and verification effort; XS and S use the short template
    #[arg(long, ignore_case = true)]
    size: Size,
}

#[derive(Clone, Copy, ValueEnum)]
#[value(rename_all = "UPPER")]
enum Size {
    Xs,
    S,
    M,
    L,
    Xl,
}

pub fn run(args: Args) -> Result {
    let title = args.title.trim();
    if title.is_empty() || title.contains(char::is_control) {
        return Err("the title must be one non-empty line".into());
    }
    let (size, template) = match args.size {
        Size::Xs => ("XS", "_template-task-s.md"),
        Size::S => ("S", "_template-task-s.md"),
        Size::M => ("M", "_template-task.md"),
        Size::L => ("L", "_template-task.md"),
        Size::Xl => ("XL", "_template-task.md"),
    };

    let mwp = project::find_mwp_dir()?;
    let open = mwp.join("tasks").join("open");
    let template = open.join(template);
    let text = fs::read_to_string(&template).map_err(|e| format!("{}: {e}", template.display()))?;

    let id = project::new_id(&mwp, "Task")?;
    let text = doc::set_field(&text, "size", size)
        .replace("{{Task-YYMMDD-xxxx}}", &id)
        .replace("{{YYYY-MM-DD}}", &project::today("%Y-%m-%d"))
        .replace("{{Title}}", title);

    let path = open.join(format!("{id}-{}.md", slug(title)));
    fs::File::create_new(&path)
        .and_then(|mut file| file.write_all(text.as_bytes()))
        .map_err(|e| format!("{}: {e}", path.display()))?;
    println!("{}", path.display());
    Ok(())
}

/// The title as a file and branch name: lowercase ASCII words joined by `-`.
fn slug(title: &str) -> String {
    let mut slug = String::new();
    for c in title.to_lowercase().chars() {
        let c = match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            c => c,
        };
        if c.is_ascii_alphanumeric() {
            slug.push(c);
        } else if !slug.is_empty() && !slug.ends_with('-') {
            slug.push('-');
        }
    }
    slug.truncate(50);
    match slug.trim_end_matches('-') {
        "" => "task".to_string(),
        slug => slug.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slug_is_safe_for_files_and_branches() {
        assert_eq!(
            slug("Cálculo do total: 10% / opção"),
            "calculo-do-total-10-opcao"
        );
        assert_eq!(slug("../../x"), "x");
        assert_eq!(slug("注文"), "task");
        assert!(slug(&"a ".repeat(80)).len() <= 50);
    }
}

use crate::doc::{self, Doc};
use crate::project::{self, Result};
use std::fs;
use std::path::Path;

const BEGIN: &str = "<!-- mwp:map:begin -->";
const END: &str = "<!-- mwp:map:end -->";

#[derive(clap::Args)]
pub struct Args {
    /// Update the table in mwp/map.md; without options, the table is only printed
    #[arg(long, conflicts_with = "check")]
    write: bool,
    /// Fail if the table in mwp/map.md is out of date
    #[arg(long)]
    check: bool,
}

pub fn run(args: Args) -> Result {
    let mwp = project::find_mwp_dir()?;
    let docs = doc::load_all(&mwp)?;
    if !args.write && !args.check {
        print!("{}", table(&docs));
        return Ok(());
    }
    match updated(&mwp, &docs)? {
        None => println!("mwp/map.md is up to date"),
        Some(_) if args.check => {
            return Err("mwp/map.md is out of date; run `mwp map --write`".into());
        }
        Some(text) => {
            fs::write(mwp.join("map.md"), text)?;
            println!("mwp/map.md updated");
        }
    }
    Ok(())
}

/// The new content of `map.md`, or None when it is already right.
pub fn updated(mwp: &Path, docs: &[Doc]) -> Result<Option<String>> {
    let text = fs::read_to_string(mwp.join("map.md")).map_err(|e| format!("mwp/map.md: {e}"))?;
    let (before, rest) = text
        .split_once(BEGIN)
        .ok_or_else(|| format!("mwp/map.md: no `{BEGIN}` marker"))?;
    let (current, after) = rest
        .split_once(END)
        .ok_or_else(|| format!("mwp/map.md: no `{END}` marker"))?;

    let mut new = format!("\n{}", table(docs));
    if text.contains("\r\n") {
        new = new.replace('\n', "\r\n");
    }
    Ok((current != new).then(|| format!("{before}{BEGIN}{new}{END}{after}")))
}

fn table(docs: &[Doc]) -> String {
    let mut modules: Vec<&Doc> = docs.iter().filter(|doc| doc.kind == "module").collect();
    modules.sort_by_key(|doc| doc.id());

    let mut table = String::from(
        "| ID | Type | Summary | Code | Tests | Depends on |\n|---|---|---|---|---|---|\n",
    );
    for module in modules {
        let paths = |key| {
            let paths: Vec<_> = module
                .list(key)
                .iter()
                .map(|path| format!("`{path}`"))
                .collect();
            paths.join(", ")
        };
        let cells = [
            module.id(),
            module.get("type"),
            module.get("summary"),
            paths("code"),
            paths("tests"),
            module.list("depends_on").join(", "),
        ];
        for cell in cells {
            let cell = cell.replace('\n', " ").replace('|', "\\|");
            table.push_str(&format!("| {} ", if cell.is_empty() { "—" } else { &cell }));
        }
        table.push_str("|\n");
    }
    table
}

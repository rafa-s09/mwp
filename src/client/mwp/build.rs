//! Copies the repository's `templates/` next to the built executable, where `mwp init` reads it.

use std::path::{Path, PathBuf};
use std::{env, fs, io};

fn main() {
    let source = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("../../../templates");
    println!("cargo:rerun-if-changed={}", source.display());
    println!("cargo:rerun-if-changed=build.rs");

    // OUT_DIR is <target>/<profile>/build/mwp-<hash>/out; the executable goes in <target>/<profile>.
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let target = out.ancestors().nth(3).unwrap().join("templates");

    // Start clean, so files deleted from the template do not survive in the copy.
    if target.exists() {
        fs::remove_dir_all(&target).expect("cannot clean the old templates copy");
    }
    copy_dir(&source, &target).expect("cannot copy templates/ next to the executable");
}

fn copy_dir(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let dest = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir(&entry.path(), &dest)?;
        } else {
            fs::copy(entry.path(), dest)?;
        }
    }
    Ok(())
}

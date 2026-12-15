//! Copies the repository's templates and skills next to the built executable, where `mwp init`
//! reads them, and gives the Windows executable its icon.

use std::path::{Path, PathBuf};
use std::{env, fs, io};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap();
    // OUT_DIR is <target>/<profile>/build/mwp-<hash>/out; the executable goes in <target>/<profile>.
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let executable_dir = out.ancestors().nth(3).unwrap();

    for (from, to) in [
        ("../../../templates", "templates"),
        ("../../skill", "skills"),
    ] {
        let source = Path::new(&manifest_dir).join(from);
        let target = executable_dir.join(to);
        println!("cargo:rerun-if-changed={}", source.display());
        // Start clean, so files deleted from the source do not survive in the copy.
        if target.exists() {
            fs::remove_dir_all(&target).unwrap_or_else(|e| panic!("cannot clean {to}/: {e}"));
        }
        copy_dir(&source, &target).unwrap_or_else(|e| panic!("cannot copy {to}/: {e}"));
    }

    #[cfg(windows)]
    set_icon(&Path::new(&manifest_dir).join("../../../assets/icone/icon.ico"));
}

#[cfg(windows)]
fn set_icon(icon: &Path) {
    println!("cargo:rerun-if-changed={}", icon.display());
    winresource::WindowsResource::new()
        .set_icon(icon.to_str().expect("the icon's path must be UTF-8"))
        .compile()
        .unwrap_or_else(|e| panic!("cannot add the icon: {e}"));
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

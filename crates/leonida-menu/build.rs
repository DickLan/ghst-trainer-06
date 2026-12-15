//! Maintain one sorted, compact set of non-ASCII characters for each UI font.
//! Scan both crates so adding a page, data table or notification needs no font edit.
use std::{collections::BTreeSet, env, fs, io, path::Path};

fn collect(dir: &Path, letters: &mut BTreeSet<char>) -> io::Result<()> {
    println!("cargo:rerun-if-changed={}", dir.display());
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        let path = entry.path();
        if ty.is_dir() {
            collect(&path, letters)?;
        } else if ty.is_file() && path.extension().is_some_and(|ext| ext == "rs") {
            letters.extend(
                fs::read_to_string(path)?
                    .chars()
                    .filter(|c| !c.is_ascii() && c.len_utf16() == 1),
            );
        }
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let mut letters = BTreeSet::new();
    collect(Path::new("src"), &mut letters)?;
    collect(Path::new("../ghst-trainer/src"), &mut letters)?;
    let out = env::var_os("OUT_DIR").expect("Cargo build output");
    fs::write(
        Path::new(&out).join("ui-letters.txt"),
        letters.into_iter().collect::<String>(),
    )
}

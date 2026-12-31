//! Each public function has a `# How it fits` paragraph with an intra-doc link.

use std::fs;
use std::path::{Path, PathBuf};

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        // Generated forms inherit the documentation and coverage of their plain function.
        if path.file_name().is_some_and(|name| name == "generated") {
            continue;
        }
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

#[test]
fn every_public_function_has_how_it_fits_with_a_crate_link() {
    let mut files = Vec::new();
    rust_files(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut files,
    );
    let mut checked = 0;
    let mut bad = Vec::new();
    for file in files {
        let text = fs::read_to_string(&file).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        for (i, line) in lines.iter().enumerate() {
            let t = line.trim_start();
            if !(t.starts_with("pub fn ") || t.starts_with("pub const fn ")) {
                continue;
            }
            let mut start = i;
            while start > 0 {
                let p = lines[start - 1].trim_start();
                if p.starts_with("///") || p.starts_with("#[") {
                    start -= 1;
                } else {
                    break;
                }
            }
            let docs = &lines[start..i];
            checked += 1;
            let Some(h) = docs.iter().position(|l| l.trim() == "/// # How it fits") else {
                bad.push(format!("{}:{}: no How it fits", file.display(), i + 1));
                continue;
            };
            let body: String = docs[h + 1..]
                .iter()
                .take_while(|l| !l.trim_start().starts_with("/// # "))
                .copied()
                .collect::<Vec<_>>()
                .join("\n");
            if !body.contains("](crate::") && !body.contains("[`") {
                bad.push(format!("{}:{}: no intra-doc link", file.display(), i + 1));
            }
        }
    }
    assert!(checked > 50, "too few public functions found: {checked}");
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

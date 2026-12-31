//! Puts the plugin inside the program, so that installing it needs neither git nor a second download.

use std::fmt::Write as _;
use std::path::Path;

const PARTS: [&str; 6] = [".claude-plugin", "agents", "hooks", "skills", "templates", "ui"];
const STUDIO: [&str; 4] = ["README.md", "draw.py", "kit3d.py", "render.py"];
/// Folders and files a developer may have and nobody else should receive.
const OUT: [&str; 7] = ["node_modules", "dist", "target", "__pycache__", "test-results", ".env", ".DS_Store"];

fn add(root: &Path, at: &str, list: &mut String) {
    let path = root.join(at);
    if path.is_dir() {
        let mut names: Vec<_> = std::fs::read_dir(&path)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().expect("file names in the plugin are UTF-8"))
            .filter(|n| !OUT.contains(&n.as_str()))
            .collect();
        names.sort();
        names.iter().for_each(|n| add(root, &format!("{at}/{n}"), list));
    } else {
        writeln!(list, "    ({at:?}, include_bytes!({:?})),", path.to_str().unwrap()).unwrap();
    }
}

fn main() {
    let root = Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("../..");
    let root = root.canonicalize().expect("shiprage is built from its repository");
    let mut list = String::from("pub const FILES: &[(&str, &[u8])] = &[\n");
    for part in PARTS {
        println!("cargo::rerun-if-changed={}", root.join(part).display());
        add(&root, part, &mut list);
    }
    for file in STUDIO {
        println!("cargo::rerun-if-changed={}", root.join("studio").join(file).display());
        add(&root, &format!("studio/{file}"), &mut list);
    }
    list.push_str("];\n");
    std::fs::write(Path::new(&std::env::var("OUT_DIR").unwrap()).join("plugin.rs"), list).unwrap();
}

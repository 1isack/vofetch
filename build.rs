fn main() {
    use std::env;
    use std::fs::{self, File};
    use std::io::Write;
    use std::path::Path;

    let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap();
    let out_dir = env::var("OUT_DIR").unwrap();

    let ascii_dir = Path::new(&manifest_dir).join("ascii");
    let generated = Path::new(&out_dir).join("logos.rs");

    let mut names = Vec::new();

    for entry in fs::read_dir(&ascii_dir).expect("failed to read ascii directory") {
        let entry = entry.expect("failed to read ascii entry");
        let path = entry.path();

        if path.is_file() {
            if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                names.push(name.to_string());
            }
        }
    }

    names.sort();

    let mut out = File::create(&generated).expect("failed to create generated logos");

    writeln!(out, "pub fn get(name: &str) -> Option<&'static str> {{").unwrap();

    writeln!(out, "    match name {{").unwrap();

    for name in &names {
        let path = ascii_dir.join(name);

        let source = fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("failed to read {}: {}", path.display(), e));

        let literal = format!("{source:?}");

        writeln!(out, "        {:?} => Some({}),", name, literal).unwrap();
    }

    writeln!(out, "        _ => None,").unwrap();
    writeln!(out, "    }}").unwrap();
    writeln!(out, "}}").unwrap();

    writeln!(out).unwrap();

    writeln!(out, "pub fn list() -> &'static [&'static str] {{").unwrap();

    writeln!(out, "    &[").unwrap();

    for name in &names {
        writeln!(out, "        {:?},", name).unwrap();
    }

    writeln!(out, "    ]").unwrap();
    writeln!(out, "}}").unwrap();

    println!("cargo:rerun-if-changed=ascii");
}

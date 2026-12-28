use std::{env, fmt::Write, fs, path::Path};
fn main() {
    println!("cargo:rerun-if-changed=../../assets");
    for (dossier, f, sortie) in [("../../assets/icones", "svg", "icones.rs")] {
        let mut s = format!("pub fn {f}(n: &str) -> Option<&'static [u8]> {{ Some(match n {{\n");
        let mut l: Vec<_> = fs::read_dir(dossier)
            .unwrap()
            .map(|e| e.unwrap().path())
            .collect();
        l.sort();
        for p in l {
            let a = fs::canonicalize(&p).unwrap();
            writeln!(
                s,
                "{:?} => include_bytes!({:?}),",
                p.file_stem().unwrap().to_str().unwrap(),
                a.to_str().unwrap()
            )
            .unwrap()
        }
        s += "_ => return None }) }\n";
        fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join(sortie), s).unwrap();
    }
    if env::var("CARGO_CFG_WINDOWS").is_ok() && Path::new("../../assets/app.res").exists() {
        println!(
            "cargo:rustc-link-arg-bins={}",
            fs::canonicalize("../../assets/app.res").unwrap().display()
        )
    }
}

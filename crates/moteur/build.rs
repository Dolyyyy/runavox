use std::{env, fmt::Write, fs, path::Path};
fn main() {
    println!("cargo:rerun-if-changed=../../sons");
    println!("cargo:rerun-if-changed=../../voix");
    for (dossier, f, sortie) in [("../../sons", "ogg", "sons.rs")] {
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
    let mut s = String::from("pub const TOUTES: &[(&str, &str)] = &[\n");
    let mut l: Vec<_> = fs::read_dir("../../voix")
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .collect();
    l.sort();
    for p in l {
        let a = fs::canonicalize(&p).unwrap();
        writeln!(
            s,
            "({:?}, include_str!({:?})),",
            p.file_stem().unwrap().to_str().unwrap(),
            a.to_str().unwrap()
        )
        .unwrap()
    }
    s += "];\n";
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("voix.rs"), s).unwrap();
}

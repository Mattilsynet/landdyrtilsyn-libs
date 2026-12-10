use std::{collections::BTreeMap, env, fs, path::Path};

const STYLES_JSON: &str = "assets/styles.json";

fn main() {
    println!("cargo::rerun-if-changed={STYLES_JSON}");

    let json = fs::read_to_string(STYLES_JSON).expect("read assets/styles.json");
    let classes: BTreeMap<String, String> =
        serde_json::from_str(&json).expect("assets/styles.json is a map of class name to class");

    let fields: String = classes
        .keys()
        .map(|name| format!("    pub {name}: &'static str,\n"))
        .collect();
    let values: String = classes
        .iter()
        .map(|(name, class)| format!("    {name}: {class:?},\n"))
        .collect();

    let code = format!(
        "pub struct Styles {{\n{fields}}}\n\npub const STYLES: Styles = Styles {{\n{values}}};\n"
    );

    let out = Path::new(&env::var("OUT_DIR").expect("OUT_DIR is set by cargo")).join("styles.rs");
    fs::write(out, code).expect("write generated styles.rs");
}

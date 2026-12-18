//! What the program is made with besides its code: the icon the taskbar, the window and the file
//! show, and the values of the style table, which become constants.

use std::error::Error;
use std::fmt::Write as _;
use std::path::PathBuf;
use std::{env, fs};

/// The resource file that names the icon, and the icon it names.
const RESOURCES: &str = "app.rc";
const ICON: &str = "assets/icon.ico";
/// The style table.
const STYLE: &str = "src/style.ron";

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo:rerun-if-changed={RESOURCES}");
    println!("cargo:rerun-if-changed={ICON}");
    println!("cargo:rerun-if-changed={STYLE}");
    // The icon is part of the product, so a machine that cannot compile it fails the build rather
    // than making an executable without one.
    embed_resource::compile(RESOURCES, embed_resource::NONE).manifest_required()?;

    let table = fs::read_to_string(STYLE)?;
    let constants = constants(&table).map_err(|problem| format!("{STYLE}: {problem}"))?;
    let out = PathBuf::from(env::var("OUT_DIR")?).join("style.rs");
    fs::write(out, constants)?;
    Ok(())
}

/// The Rust constants of a style table: a constant for each name, in capitals, with the comment
/// above the name as its documentation.
fn constants(table: &str) -> Result<String, String> {
    let values: ron::Value = ron::from_str(table).map_err(|error| error.to_string())?;
    let ron::Value::Map(values) = values else {
        return Err("expected a list of names with their numbers in parentheses".to_owned());
    };
    let mut numbers = std::collections::BTreeMap::new();
    for (name, value) in values.iter() {
        let (ron::Value::String(name), ron::Value::Number(number)) = (name, value) else {
            return Err(format!("{name:?} is not a name with a number"));
        };
        numbers.insert(name.clone(), number.into_f64());
    }

    // The comment above each name, read from the text, since a comment is not in the value.
    let mut written = String::new();
    let mut comment: Vec<&str> = Vec::new();
    let mut seen = 0;
    for line in table.lines().map(str::trim) {
        if let Some(words) = line.strip_prefix("//") {
            comment.push(words.trim());
            continue;
        }
        let name = line
            .split_once(':')
            .map(|(name, _)| name.trim())
            .filter(|name| numbers.contains_key(*name));
        if let Some(name) = name {
            for words in &comment {
                writeln!(written, "/// {words}").map_err(|error| error.to_string())?;
            }
            let value = numbers[name];
            writeln!(
                written,
                "pub(crate) const {}: f32 = {value:?};",
                name.to_uppercase()
            )
            .map_err(|error| error.to_string())?;
            seen += 1;
        }
        comment.clear();
    }
    if seen != numbers.len() {
        return Err("every name must stand alone on its own line".to_owned());
    }
    Ok(written)
}

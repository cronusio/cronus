//! What the program is made with besides its code: the icon the taskbar, the window and the file
//! show, and the named values of the style table, which become constants.

use std::error::Error;
use std::fmt::{self, Write as _};
use std::path::PathBuf;
use std::{env, fs};

use cronus_style::Sheet;

#[path = "src/sheet_names.rs"]
mod sheet_names;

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
    let sheet =
        Sheet::read(&table, sheet_names::NAMES).map_err(|fault| format!("{STYLE}:{fault}"))?;
    let out = PathBuf::from(env::var("OUT_DIR")?).join("style.rs");
    fs::write(out, constants(&sheet, &table)?)?;
    Ok(())
}

/// The Rust constants of the named values: one for each, its name in capitals, with the comment
/// above it in the table as its documentation.
fn constants(sheet: &Sheet, table: &str) -> Result<String, fmt::Error> {
    let mut written = String::new();
    for (name, value) in sheet.values() {
        for words in note_above(name, table) {
            writeln!(written, "/// {words}")?;
        }
        // A value the table uses itself need not be used by the code as well.
        if table.contains(&format!("\"${name}\"")) {
            writeln!(written, "#[allow(dead_code)]")?;
        }
        writeln!(
            written,
            "pub(crate) const {}: f32 = {value:?};",
            name.to_uppercase()
        )?;
    }
    Ok(written)
}

/// The lines of comment right above the first line that begins with this name. They are read from
/// the text, since a comment is no part of what was read from it.
fn note_above<'t>(name: &str, table: &'t str) -> Vec<&'t str> {
    let mut note = Vec::new();
    for line in table.lines().map(str::trim) {
        if let Some(words) = line.strip_prefix("//") {
            note.push(words.trim());
        } else if line
            .split_once(':')
            .is_some_and(|(start, _)| start.trim() == name)
        {
            return note;
        } else {
            note.clear();
        }
    }
    Vec::new()
}

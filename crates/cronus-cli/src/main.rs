//! Cronus on the command line: `cronus <group> <verb> [value]`. It reads the same list of commands
//! as the window and changes the same files, which a running window follows.

mod answer;
mod carried_out;
mod line;

use std::ffi::OsString;
use std::io::{self, Write as _};
use std::process::ExitCode;

use answer::Answer;
use line::Places;

fn main() -> ExitCode {
    let words: Vec<OsString> = std::env::args_os().skip(1).collect();
    let system = sys_locale::get_locale();
    let Answer {
        output,
        notes,
        outcome,
    } = line::answer(&words, &Places::of_the_person(), system.as_deref());

    // Who reads the output may have stopped reading, which is no failure of ours.
    let _ = io::stdout().write_all(output.as_bytes());
    let _ = io::stderr().write_all(notes.as_bytes());
    outcome.into()
}

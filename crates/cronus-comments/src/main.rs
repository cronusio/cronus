//! `cargo comments`: the queue of comments on the interface from the command line, for whoever
//! carries them out.

use std::fmt::Write as _;
use std::process::ExitCode;
use std::time::Duration;
use std::{env, thread};

use cronus_comments::{Comment, Queue, State, Trouble};

const USAGE: &str = "\
Comments left on the parts of the running window of `cargo dev`.

cargo comments [list]           those that are open or taken
cargo comments list all         those that are done as well
cargo comments show <number>    all that is known of one, with the picture of the window
cargo comments wait             waits until one is open, then lists the open ones
cargo comments take <number>    says that you work on it, so that nobody else begins
cargo comments done <number> <what was done>
                                answers it; the answer is shown in the window
cargo comments remove <number>  forgets one with its picture; for the person who left it
";

/// How often the queue is looked at while waiting.
const LOOK_EVERY: Duration = Duration::from_millis(500);

/// Why there is nothing to print.
#[derive(Debug, PartialEq, Eq)]
enum Refusal {
    /// The line asks for nothing we know.
    Line(String),
    /// What it asks for cannot be done.
    Work(String),
}

impl From<Trouble> for Refusal {
    fn from(trouble: Trouble) -> Self {
        Self::Work(trouble.to_string())
    }
}

fn main() -> ExitCode {
    let words: Vec<String> = env::args().skip(1).collect();
    let Some(queue) = Queue::of_device() else {
        eprintln!("the folder .cronus in the home folder cannot be used");
        return ExitCode::FAILURE;
    };
    match answer(&words, &queue, LOOK_EVERY) {
        Ok(text) => {
            print!("{text}");
            ExitCode::SUCCESS
        }
        Err(Refusal::Work(why)) => {
            eprintln!("{why}");
            ExitCode::FAILURE
        }
        Err(Refusal::Line(why)) => {
            eprintln!("{why}\n\n{USAGE}");
            ExitCode::from(2)
        }
    }
}

/// What the line gets for an answer. `look_every` is the pause between two looks at the queue.
fn answer(words: &[String], queue: &Queue, look_every: Duration) -> Result<String, Refusal> {
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    match words.as_slice() {
        [] | ["list"] => {
            let comments = chosen(queue, |state| state != State::Done)?;
            Ok(lines(&comments, "No comment is waiting.\n"))
        }
        ["list", "all"] => {
            let comments = chosen(queue, |_| true)?;
            Ok(lines(&comments, "There are no comments.\n"))
        }
        ["wait"] => loop {
            let open = chosen(queue, |state| state == State::Open)?;
            if !open.is_empty() {
                return Ok(lines(&open, ""));
            }
            thread::sleep(look_every);
        },
        ["show", number] => {
            let number = parsed(number)?;
            let comments = queue.list()?;
            let comment = comments.iter().find(|comment| comment.number == number);
            let comment = comment.ok_or(Trouble::Missing(number))?;
            Ok(whole(comment, queue))
        }
        ["take", number] => {
            let comment = queue.take(parsed(number)?)?;
            Ok(whole(&comment, queue))
        }
        ["done", number, answer @ ..] if !answer.is_empty() => {
            let number = parsed(number)?;
            queue.finish(number, &answer.join(" "))?;
            Ok(format!("Comment {number} is done.\n"))
        }
        ["remove", number] => {
            let number = parsed(number)?;
            queue.remove(number)?;
            Ok(format!("Comment {number} is removed.\n"))
        }
        ["done", ..] => Err(Refusal::Line("say what was done".into())),
        ["help" | "--help" | "-h"] => Ok(USAGE.into()),
        _ => Err(Refusal::Line(format!(
            "not understood: {}",
            words.join(" ")
        ))),
    }
}

fn chosen(queue: &Queue, wanted: impl Fn(State) -> bool) -> Result<Vec<Comment>, Trouble> {
    let mut comments = queue.list()?;
    comments.retain(|comment| wanted(comment.state));
    Ok(comments)
}

/// The number of a comment, which may be written as `#3` too.
fn parsed(word: &str) -> Result<u32, Refusal> {
    let digits = word.strip_prefix('#').unwrap_or(word);
    digits
        .parse()
        .map_err(|_| Refusal::Line(format!("not the number of a comment: {word}")))
}

/// Each comment in short, or `none` when there is none.
fn lines(comments: &[Comment], none: &str) -> String {
    if comments.is_empty() {
        return none.into();
    }
    let mut lines = String::new();
    for comment in comments {
        let place = &comment.place;
        _ = writeln!(
            lines,
            "#{} {:<5}  {}  {}:{}",
            comment.number, comment.state, place.part, place.file, place.line
        );
        lines.push_str(&set_in(&comment.text));
    }
    lines
}

/// All that is known of a comment.
fn whole(comment: &Comment, queue: &Queue) -> String {
    let place = &comment.place;
    let [left, top, width, height] = place.bounds;
    let [across, down] = place.window;
    let picture = queue.picture(comment.number);
    let picture = if picture.is_file() {
        picture.display().to_string()
    } else {
        "none".into()
    };
    let mut text = format!("Comment {}, {}\n", comment.number, comment.state);
    text.push_str(&set_in(&comment.text));
    _ = writeln!(text, "Part:    {}", place.part);
    _ = writeln!(text, "Inside:  {}", place.around.join(" < "));
    _ = writeln!(text, "Source:  {}:{}", place.file, place.line);
    _ = writeln!(
        text,
        "Bounds:  {width}x{height} at {left},{top} in a window of {across}x{down}"
    );
    _ = writeln!(
        text,
        "Look:    theme {}, {}, language {}",
        place.theme, place.scheme, place.language
    );
    _ = writeln!(text, "Picture: {picture}");
    if let Some(answer) = &comment.answer {
        _ = writeln!(text, "Answer:  {answer}");
    }
    text
}

/// The words of a comment, each line set in.
fn set_in(words: &str) -> String {
    words.lines().map(|line| format!("    {line}\n")).collect()
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::time::Duration;
    use std::{fs, process, thread};

    use cronus_comments::{Place, Queue, State};

    use super::{Refusal, answer};

    /// The queue of one test, whose folder is removed when the test ends.
    struct Kept(PathBuf, Queue);

    impl Kept {
        fn new(name: &str) -> Self {
            let folder =
                std::env::temp_dir().join(format!("cronus-queue-{}-{name}", process::id()));
            fs::create_dir_all(&folder).unwrap();
            let queue = Queue::at(folder.join("comments.json"));
            Self(folder, queue)
        }

        fn ask(&self, line: &str) -> Result<String, Refusal> {
            let words: Vec<_> = line.split_whitespace().map(String::from).collect();
            answer(&words, &self.1, Duration::from_millis(5))
        }

        fn add(&self, text: &str) {
            let place = Place {
                part: "chat-send".into(),
                around: vec!["chat-box".into(), "chat".into()],
                file: "crates/cronus-desktop/src/chat.rs".into(),
                line: 178,
                bounds: [1180.0, 740.0, 32.0, 32.5],
                window: [1280.0, 800.0],
                theme: "nord".into(),
                scheme: "dark".into(),
                language: "ru".into(),
            };
            self.1.add(text, place, None).unwrap();
        }
    }

    impl Drop for Kept {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn the_queue_is_listed_taken_from_and_answered() {
        let kept = Kept::new("listed");
        assert_eq!(kept.ask("").unwrap(), "No comment is waiting.\n");
        kept.add("Bigger\nand rounder");
        kept.add("Move it");

        assert_eq!(
            kept.ask("list").unwrap(),
            "#1 open   chat-send  crates/cronus-desktop/src/chat.rs:178\n    Bigger\n    and rounder\n\
             #2 open   chat-send  crates/cronus-desktop/src/chat.rs:178\n    Move it\n"
        );

        let taken = kept.ask("take #1").unwrap();
        for part in [
            "Comment 1, taken\n    Bigger\n    and rounder\n",
            "Part:    chat-send\nInside:  chat-box < chat\n",
            "Source:  crates/cronus-desktop/src/chat.rs:178\n",
            "Bounds:  32x32.5 at 1180,740 in a window of 1280x800\n",
            "Look:    theme nord, dark, language ru\nPicture: none\n",
        ] {
            assert!(taken.contains(part), "{taken}");
        }
        assert_eq!(
            kept.ask("take 1"),
            Err(Refusal::Work("comment 1 is taken already".into()))
        );

        assert_eq!(
            kept.ask("done 1 It is 40 px now").unwrap(),
            "Comment 1 is done.\n"
        );
        assert!(!kept.ask("").unwrap().contains("#1"));
        assert!(kept.ask("list all").unwrap().contains("#1 done "));
        assert!(
            kept.ask("show 1")
                .unwrap()
                .ends_with("Answer:  It is 40 px now\n")
        );
    }

    #[test]
    fn the_picture_is_named_when_there_is_one() {
        let kept = Kept::new("picture");
        let place = Place::default();
        kept.1.add("Look", place, Some(b"picture")).unwrap();
        let picture = kept.1.picture(1);

        let shown = kept.ask("show 1").unwrap();
        assert!(shown.contains(&format!("Picture: {}\n", picture.display())));

        assert_eq!(kept.ask("remove 1").unwrap(), "Comment 1 is removed.\n");
        assert!(!picture.exists());
        assert_eq!(kept.ask("list all").unwrap(), "There are no comments.\n");
    }

    #[test]
    fn waiting_ends_with_the_next_open_comment() {
        let kept = Kept::new("wait");
        kept.add("Old");
        kept.ask("take 1").unwrap();

        thread::scope(|scope| {
            let waiting = scope.spawn(|| kept.ask("wait"));
            thread::sleep(Duration::from_millis(50));
            assert!(!waiting.is_finished());
            kept.add("New");
            let came = waiting.join().unwrap().unwrap();
            assert!(
                came.starts_with("#2 open") && !came.contains("#1"),
                "{came}"
            );
        });
        // One that is open already ends it at once.
        assert!(kept.ask("wait").unwrap().contains("New"));
        assert_eq!(kept.1.list().unwrap()[1].state, State::Open);
    }

    #[test]
    fn a_line_that_is_not_understood_is_told_from_work_that_fails() {
        let kept = Kept::new("refused");
        for line in ["burn", "show", "show x", "done 1", "list some", "take 1 2"] {
            assert!(matches!(kept.ask(line), Err(Refusal::Line(_))), "{line}");
        }
        assert_eq!(
            kept.ask("show 4"),
            Err(Refusal::Work("there is no comment 4".into()))
        );
        assert!(kept.ask("--help").unwrap().contains("cargo comments wait"));
    }
}

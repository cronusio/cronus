//! Comments the developer leaves on the parts of the running window, and the queue they stand in
//! until they are carried out. The window of a development build writes them, and whoever changes
//! the interface, an AI agent above all, reads them and answers. Both go through one file on the
//! device, so neither has to run while the other works.

use std::path::{Path, PathBuf};
use std::{error, fmt, fs, io};

use cronus_core::kept_file::{self, Stamp, Unreadable};
use cronus_core::places;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// How far a comment has come.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum State {
    /// Nobody works on it yet.
    Open,
    /// Somebody works on it.
    Taken,
    /// It was carried out, and the comment has an answer.
    Done,
}

impl fmt::Display for State {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(match self {
            Self::Open => "open",
            Self::Taken => "taken",
            Self::Done => "done",
        })
    }
}

/// What a comment is about: the part of the window, where it is written, and how the window looked.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Place {
    /// The name of the part, by which tests find it as well.
    pub part: String,
    /// The parts it stands in, the nearest first.
    pub around: Vec<String>,
    /// The source file of the part, from the root of the project, and the line in it.
    pub file: String,
    pub line: u32,
    /// Left, top, width and height of the part in the window.
    pub bounds: [f32; 4],
    /// Width and height of the window.
    pub window: [f32; 2],
    pub theme: String,
    pub scheme: String,
    pub language: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Comment {
    /// Stays with the comment and is never given to another one.
    pub number: u32,
    pub state: State,
    pub text: String,
    /// What was done about it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answer: Option<String>,
    #[serde(default)]
    pub place: Place,
}

/// Why something could not be done with the comments.
#[derive(Debug)]
pub enum Trouble {
    Unreadable(Unreadable),
    Unwritten(io::Error),
    /// There is no comment of this number.
    Missing(u32),
    /// The comment is past what was asked for: taken, or carried out.
    Late(u32, State),
}

impl fmt::Display for Trouble {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreadable(error) => write!(f, "the comments cannot be read: {error}"),
            Self::Unwritten(error) => write!(f, "the comments cannot be written: {error}"),
            Self::Missing(number) => write!(f, "there is no comment {number}"),
            Self::Late(number, state) => write!(f, "comment {number} is {state} already"),
        }
    }
}

impl error::Error for Trouble {}

/// The file with the comments, and beside it the folder with the pictures of the window.
#[derive(Clone, Debug)]
pub struct Queue {
    file: PathBuf,
}

impl Queue {
    /// The queue of this device, or nothing when the folder of the person cannot be used.
    pub fn of_device() -> Option<Self> {
        places::ready().map(|places| Self::at(places.comments()))
    }

    pub fn at(file: PathBuf) -> Self {
        Self { file }
    }

    /// Tells one saved state of the queue from another.
    pub fn stamp(&self) -> Stamp {
        kept_file::stamp(&self.file)
    }

    /// Every comment, the oldest first.
    pub fn list(&self) -> Result<Vec<Comment>, Trouble> {
        let stored = kept_file::look(&self.file).map_err(Trouble::Unreadable)?;
        comments_of(&stored.unwrap_or_default())
    }

    /// Where the picture of a comment is kept. A comment may have none.
    pub fn picture(&self, number: u32) -> PathBuf {
        self.file.with_extension("").join(format!("{number}.png"))
    }

    /// Puts a comment at the end of the queue, with a picture of the window if there is one, and
    /// gives its number. The picture is there before the comment is, so that whoever waits for the
    /// comment finds both.
    pub fn add(&self, text: &str, place: Place, picture: Option<&[u8]>) -> Result<u32, Trouble> {
        self.change(|comments, last| {
            *last += 1;
            if let Some(picture) = picture {
                self.keep_picture(*last, picture)
                    .map_err(Trouble::Unwritten)?;
            }
            comments.push(Comment {
                number: *last,
                state: State::Open,
                text: text.to_owned(),
                answer: None,
                place,
            });
            Ok(*last)
        })
    }

    fn keep_picture(&self, number: u32, picture: &[u8]) -> io::Result<()> {
        let path = self.picture(number);
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        fs::write(path, picture)
    }

    /// Gives a comment other words. It waits again, whatever was done about the words before.
    pub fn rewrite(&self, number: u32, text: &str) -> Result<(), Trouble> {
        self.change(|comments, _| {
            let comment = find(comments, number)?;
            comment.text = text.to_owned();
            comment.state = State::Open;
            comment.answer = None;
            Ok(())
        })
    }

    /// Says that somebody works on the comment, so that nobody else begins.
    pub fn take(&self, number: u32) -> Result<Comment, Trouble> {
        self.change(|comments, _| {
            let comment = find(comments, number)?;
            if comment.state != State::Open {
                return Err(Trouble::Late(number, comment.state));
            }
            comment.state = State::Taken;
            Ok(comment.clone())
        })
    }

    /// Says what was done about the comment.
    pub fn finish(&self, number: u32, answer: &str) -> Result<(), Trouble> {
        self.change(|comments, _| {
            let comment = find(comments, number)?;
            if comment.state == State::Done {
                return Err(Trouble::Late(number, State::Done));
            }
            comment.state = State::Done;
            comment.answer = Some(answer.to_owned());
            Ok(())
        })
    }

    /// Takes a comment out of the queue, together with its picture.
    pub fn remove(&self, number: u32) -> Result<(), Trouble> {
        self.change(|comments, _| {
            find(comments, number)?;
            comments.retain(|comment| comment.number != number);
            Ok(())
        })?;
        match fs::remove_file(self.picture(number)) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(Trouble::Unwritten(error)),
            _ => Ok(()),
        }
    }

    /// Changes the comments while no other program does. `work` is told the last number given too.
    /// A file that cannot be read is left as it is, and so is one that `work` refuses to change.
    fn change<T>(
        &self,
        work: impl FnOnce(&mut Vec<Comment>, &mut u32) -> Result<T, Trouble>,
    ) -> Result<T, Trouble> {
        change_file(&self.file, |stored| {
            let mut comments = comments_of(stored)?;
            let given = stored.get("last").and_then(Value::as_u64);
            let largest = comments.iter().map(|comment| comment.number).max();
            let mut last = given
                .and_then(|last| u32::try_from(last).ok())
                .max(largest)
                .unwrap_or_default();
            let done = work(&mut comments, &mut last)?;
            let comments =
                serde_json::to_value(comments).map_err(|error| Trouble::Unwritten(error.into()))?;
            stored.insert("last".into(), last.into());
            stored.insert("comments".into(), comments);
            Ok(done)
        })
    }
}

fn change_file<T>(
    file: &Path,
    work: impl FnOnce(&mut Map<String, Value>) -> Result<T, Trouble>,
) -> Result<T, Trouble> {
    kept_file::alone(file, || {
        let stored = kept_file::look(file).map_err(Trouble::Unreadable)?;
        let mut stored = stored.unwrap_or_default();
        let done = work(&mut stored)?;
        kept_file::write(file, stored).map_err(Trouble::Unwritten)?;
        Ok(done)
    })
}

fn comments_of(stored: &Map<String, Value>) -> Result<Vec<Comment>, Trouble> {
    let Some(comments) = stored.get("comments") else {
        return Ok(Vec::new());
    };
    Vec::deserialize(comments).map_err(|error| Trouble::Unreadable(Unreadable::Damaged(error)))
}

fn find(comments: &mut [Comment], number: u32) -> Result<&mut Comment, Trouble> {
    comments
        .iter_mut()
        .find(|comment| comment.number == number)
        .ok_or(Trouble::Missing(number))
}

#[cfg(test)]
pub(crate) mod tests {
    use std::fs;
    use std::path::PathBuf;

    use super::{Place, Queue, State, Trouble};

    /// The queue of one test, whose folder is removed when the test ends.
    pub(crate) struct Kept {
        folder: PathBuf,
        pub(crate) queue: Queue,
    }

    impl Kept {
        pub(crate) fn new(name: &str) -> Self {
            let folder =
                std::env::temp_dir().join(format!("cronus-comments-{}-{name}", std::process::id()));
            fs::create_dir_all(&folder).unwrap();
            Self {
                queue: Queue::at(folder.join("comments.json")),
                folder,
            }
        }
    }

    impl Drop for Kept {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.folder);
        }
    }

    pub(crate) fn place(part: &str) -> Place {
        Place {
            part: part.into(),
            around: vec!["chat-box".into(), "chat".into()],
            file: "crates/cronus-desktop/src/chat.rs".into(),
            line: 178,
            bounds: [1180.0, 740.0, 32.0, 32.0],
            window: [1280.0, 800.0],
            theme: "nord".into(),
            scheme: "dark".into(),
            language: "ru".into(),
        }
    }

    #[test]
    fn a_comment_goes_through_the_queue_and_is_answered() {
        let kept = Kept::new("through");
        let queue = &kept.queue;
        assert!(queue.list().unwrap().is_empty());

        assert_eq!(queue.add("Bigger", place("chat-send"), None).unwrap(), 1);
        let taken = queue.take(1).unwrap();
        assert_eq!((taken.state, taken.text.as_str()), (State::Taken, "Bigger"));
        // Nobody else can begin on it.
        assert!(matches!(queue.take(1), Err(Trouble::Late(1, State::Taken))));

        queue.finish(1, "It is 32 px now").unwrap();
        let comment = &queue.list().unwrap()[0];
        assert_eq!(comment.state, State::Done);
        assert_eq!(comment.answer.as_deref(), Some("It is 32 px now"));
        assert_eq!(comment.place, place("chat-send"));
        assert!(matches!(
            queue.finish(1, "Again"),
            Err(Trouble::Late(1, State::Done))
        ));
    }

    #[test]
    fn other_words_send_a_comment_back_to_the_queue() {
        let kept = Kept::new("rewrite");
        let queue = &kept.queue;
        queue.add("Bigger", place("chat-send"), None).unwrap();
        queue.finish(1, "Done").unwrap();

        queue.rewrite(1, "Bigger still").unwrap();

        let comment = &queue.list().unwrap()[0];
        assert_eq!((comment.state, &comment.answer), (State::Open, &None));
        assert_eq!(comment.text, "Bigger still");
    }

    #[test]
    fn a_number_is_never_given_twice_and_a_picture_goes_with_its_comment() {
        let kept = Kept::new("numbers");
        let queue = &kept.queue;
        queue.add("One", place("a"), None).unwrap();
        queue.add("Two", place("b"), Some(b"picture")).unwrap();
        let picture = queue.picture(2);
        assert_eq!(fs::read(&picture).unwrap(), b"picture");
        assert!(!queue.picture(1).exists());

        queue.remove(2).unwrap();
        queue.remove(1).unwrap();

        assert!(!picture.exists());
        assert!(matches!(queue.remove(1), Err(Trouble::Missing(1))));
        assert_eq!(queue.add("Three", place("c"), None).unwrap(), 3);
    }

    #[test]
    fn a_damaged_file_is_told_of_and_left_as_it_is() {
        let kept = Kept::new("damaged");
        let file = kept.folder.join("comments.json");
        for text in ["{\"comments\": [", "{\"comments\": [{\"number\": \"x\"}]}"] {
            fs::write(&file, text).unwrap();
            assert!(matches!(kept.queue.list(), Err(Trouble::Unreadable(_))));
            assert!(kept.queue.add("Text", place("a"), None).is_err());
            assert_eq!(fs::read_to_string(&file).unwrap(), text);
        }
    }

    #[test]
    fn what_changes_nothing_writes_nothing() {
        let kept = Kept::new("nothing");
        assert!(matches!(kept.queue.take(7), Err(Trouble::Missing(7))));
        assert_eq!(kept.queue.stamp(), None);
    }
}

# comments — binding for rust

## Interface

The package `cronus-comments` in `crates/cronus-comments`, a library and a program without GPUI, and the modules `crate::part` and `crate::comments` in `crates/cronus-desktop`, the second behind the feature `devtools`.

## Units

### comments.b1 — The queue

`Queue` is the file `comments.json` in the local part of the person's folder (folders.b1) and the folder `comments` with the pictures beside it. It reads and changes the file through `cronus_core::kept_file` (commands.b7), under its lock. `add` writes the picture before the comment, `take`, `finish`, `rewrite` and `remove` change one by its number, and the last number given is kept in the file. What goes wrong is a `Trouble`.

- Defines: Queue, Comment, Place, State, Trouble
- Visibility: interface
- Realizes: comments.3
- Accept: unit tests over a temporary directory of every change, of the numbers, of the pictures, of a damaged file and of writers at the same time
- Rev: 2 — C94

### comments.b2 — The parts of the window

`Part::part` names an element for the tests, as `debug_selector` does, and is compiled into every build. With the feature `devtools` it also lays a canvas of no weight over the element, which records the name, the `Location` of the caller and the bounds clipped to what is seen into the global `marks`, but only while the mode is on. Functions that make a part for others carry `#[track_caller]`, so that the line is that of the place that asked for the part. A list whose children are counted keeps to `debug_selector`, because the canvas would be one of them. `Tipped` names the buttons of the library, which take no child. `marks::at` gives the part on top at a point and those it stands in.

- Defines: Part, Mark
- Visibility: internal
- Realizes: comments.1
- Accept: a test finds the inner and the outer parts at a point; all other tests of the window pass with the feature and without it
- Rev: 1 — C82

### comments.b3 — The tool in the window

`crate::comments::Comments` is an entity of `Shell`. In the mode an element that is painted first listens to presses in the capture phase, so that nothing under the tool gets them, and a `deferred` layer of the highest priority holds the shade, the label, the numbers and the form. What stands where is asked for in the prepaint of that layer, after all parts were laid out. The form uses `kit::Words` and the round of the Tab key of the dialogs. It is laid out on its own in the prepaint of a canvas and placed by its real height, because GPUI moves an `anchored` element inside its margins only once it has left the window. The picture is `Window::render_to_image`, taken at the press and turned into a PNG in the background. The queue is looked at every half second, by its `Stamp`. The sizes of the tool are constants of its module, not of the style table, which the released build carries.

- Defines: Comments
- Visibility: internal
- Realizes: comments.1, comments.2, comments.4
- Accept: `#[gpui::test]`s with the feature drive the mode over the main view, a menu, a dialog and the palette, write, change and remove comments over a temporary queue, answer one from outside and measure the form at the smallest size; the real window is driven through one comment in both variants
- Rev: 1 — C82

### comments.b4 — The commands

The program of the package reads its words by a `match`, does the work through `Queue` and gives a text or a `Refusal`, which `main` writes and turns into the number it ends with. `.cargo/config.toml` names it `cargo comments`. `wait` looks at the queue every half second.

- Defines: —
- Visibility: internal
- Realizes: comments.5
- Accept: unit tests of every command and of each wrong line over a temporary queue; the built program is run beside the real window
- Rev: 1 — C82

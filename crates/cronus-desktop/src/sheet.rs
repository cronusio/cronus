//! What the style table, `style.ron`, says of the parts of the interface, and how it is put on an
//! element. The table is part of the program. In a build with the developer tools the file of the
//! project is followed while the program runs, so that a change of it is seen when it is saved.

use std::sync::LazyLock;

use cronus_style::{PartStyle, Sheet, Sides};
use gpui::{App, Pixels, Styled, px};

use crate::interface::TabsPlace;
use crate::sheet_names::NAMES;
use crate::theme;

#[cfg(feature = "devtools")]
pub(crate) use followed::follow;

/// The table the program was made with.
static BUILT: LazyLock<Sheet> = LazyLock::new(|| {
    // The build has read the same text with the same names and stops at a fault.
    Sheet::read(include_str!("style.ron"), NAMES).unwrap_or_else(|error| {
        tracing::error!(%error, "the style table cannot be read");
        Sheet::default()
    })
});

/// The table in force.
fn sheet(cx: &App) -> &Sheet {
    #[cfg(feature = "devtools")]
    if let Some(sheet) = followed::sheet(cx) {
        return sheet;
    }
    #[cfg(not(feature = "devtools"))]
    let _ = cx;
    &BUILT
}

/// The parts of the strip of tabs.
pub(crate) struct Tabs {
    /// The strip with everything in it.
    pub(crate) strip: PartStyle,
    /// One tab, and the line under the tabs of a column that adds one.
    pub(crate) tab: PartStyle,
    /// The name on a tab.
    pub(crate) name: PartStyle,
    /// What holds the buttons after the tabs.
    pub(crate) buttons: PartStyle,
}

/// The parts of the strip of tabs when it stands at `place`.
pub(crate) fn tabs(place: TabsPlace, cx: &App) -> Tabs {
    let sheet = sheet(cx);
    let variant = match place {
        TabsPlace::Top | TabsPlace::Bottom => "horizontal",
        TabsPlace::Left | TabsPlace::Right => "vertical",
    };
    let part = |path| sheet.part(path, &[variant]);
    Tabs {
        strip: part("tabs.strip"),
        tab: part("tabs.tab"),
        name: part("tabs.name"),
        buttons: part("tabs.buttons"),
    }
}

/// The parts of a panel at the side: of a workspace, of the settings and of the settings of a
/// project.
pub(crate) struct Panel {
    /// The strip along the edge that is dragged to change the width.
    pub(crate) grip: PartStyle,
    /// The head of the panel of a project: its picture, its name and a line about it.
    pub(crate) identity: PartStyle,
    /// The picture in that head. It is square.
    pub(crate) picture: PartStyle,
    /// The line under the name in that head.
    pub(crate) note: PartStyle,
    /// What stands above the list and does not scroll: the way back and the search.
    pub(crate) head: PartStyle,
    /// The list of features or sections.
    pub(crate) list: PartStyle,
    /// The heading of a group of sections in the settings.
    pub(crate) group: PartStyle,
    /// One entry: the way back, a feature, a section, the search.
    pub(crate) entry: PartStyle,
    /// The symbol in front of the words of an entry.
    pub(crate) glyph: PartStyle,
    /// The foot under the features.
    pub(crate) foot: PartStyle,
    /// One button standing alone in the foot.
    pub(crate) button: PartStyle,
    /// The frame of the player in the foot.
    pub(crate) player: PartStyle,
    /// One button of the player.
    pub(crate) player_button: PartStyle,
}

/// The parts of a panel at the side.
pub(crate) fn panel(cx: &App) -> Panel {
    let sheet = sheet(cx);
    let part = |name| sheet.part(name, &[]);
    Panel {
        grip: part("side_panel.grip"),
        identity: part("side_panel.identity"),
        picture: part("side_panel.picture"),
        note: part("side_panel.note"),
        head: part("side_panel.head"),
        list: part("side_panel.list"),
        group: part("side_panel.group"),
        entry: part("side_panel.entry"),
        glyph: part("side_panel.glyph"),
        foot: part("side_panel.foot"),
        button: part("side_panel.button"),
        player: part("side_panel.player"),
        player_button: part("side_panel.player_button"),
    }
}

/// The parts of a card of the settings, of the application and of a project.
pub(crate) struct Card {
    /// A card itself.
    pub(crate) frame: PartStyle,
    /// The name of a setting and the sign beside it.
    pub(crate) name: PartStyle,
    /// The sign that gives a changed setting back its first value. It is square.
    pub(crate) reset: PartStyle,
    /// A row of a card: words and a field, or buttons side by side.
    pub(crate) row: PartStyle,
    /// The part of a row that keeps a width of its own beside something else.
    pub(crate) beside: PartStyle,
    /// The schemes or themes to choose among.
    pub(crate) choices: PartStyle,
    /// One of them.
    pub(crate) choice: PartStyle,
    /// The small picture of a window in a choice.
    pub(crate) preview: PartStyle,
    /// One half of that picture.
    pub(crate) preview_half: PartStyle,
    /// The card in the right half.
    pub(crate) preview_card: PartStyle,
    /// A bar of the picture, standing for a line of text.
    pub(crate) preview_bar: PartStyle,
    /// The picture of a project in its card. It is square.
    pub(crate) picture: PartStyle,
    /// That picture and the words beside it.
    pub(crate) picture_row: PartStyle,
    /// The words beside the picture and the buttons under them.
    pub(crate) words: PartStyle,
}

/// The parts of a card.
pub(crate) fn card(cx: &App) -> Card {
    let sheet = sheet(cx);
    let part = |name| sheet.part(name, &[]);
    Card {
        frame: part("card.frame"),
        name: part("card.name"),
        reset: part("card.reset"),
        row: part("card.row"),
        beside: part("card.beside"),
        choices: part("card.choices"),
        choice: part("card.choice"),
        preview: part("card.preview"),
        preview_half: part("card.preview_half"),
        preview_card: part("card.preview_card"),
        preview_bar: part("card.preview_bar"),
        picture: part("card.picture"),
        picture_row: part("card.picture_row"),
        words: part("card.words"),
    }
}

/// The parts of a dialog.
pub(crate) struct Dialog {
    /// The panel of a dialog.
    pub(crate) frame: PartStyle,
    /// What stands in it: the heading, its parts and the buttons.
    pub(crate) body: PartStyle,
    /// A field with its label over it.
    pub(crate) field: PartStyle,
    /// Words and a button beside them.
    pub(crate) row: PartStyle,
    /// The line that says what will be made or why it cannot be.
    pub(crate) outcome: PartStyle,
    /// The sign of trouble in that line.
    pub(crate) trouble: PartStyle,
    /// The buttons at the foot of a dialog.
    pub(crate) buttons: PartStyle,
}

/// The parts of a dialog.
pub(crate) fn dialog(cx: &App) -> Dialog {
    let sheet = sheet(cx);
    let part = |name| sheet.part(name, &[]);
    Dialog {
        frame: part("dialog.frame"),
        body: part("dialog.body"),
        field: part("dialog.field"),
        row: part("dialog.row"),
        outcome: part("dialog.outcome"),
        trouble: part("dialog.trouble"),
        buttons: part("dialog.buttons"),
    }
}

/// The parts of the command palette and of the searches made like it.
pub(crate) struct CommandPalette {
    /// The panel.
    pub(crate) frame: PartStyle,
    /// The field at its top.
    pub(crate) field: PartStyle,
    /// One row of the list.
    pub(crate) row: PartStyle,
    /// What the list says when nothing is found.
    pub(crate) nothing: PartStyle,
    /// The symbol of the search and the mark of the row in force.
    pub(crate) glyph: PartStyle,
}

/// The parts of the command palette.
pub(crate) fn command_palette(cx: &App) -> CommandPalette {
    let sheet = sheet(cx);
    let part = |name| sheet.part(name, &[]);
    CommandPalette {
        frame: part("command_palette.frame"),
        field: part("command_palette.field"),
        row: part("command_palette.row"),
        nothing: part("command_palette.nothing"),
        glyph: part("command_palette.glyph"),
    }
}

/// The parts of the menus. Their spaces and letters have grown with the text a person set.
pub(crate) struct Menu {
    /// A list of the main menu or of a field.
    pub(crate) frame: PartStyle,
    /// The first list of the main menu, over what `frame` says.
    pub(crate) main: PartStyle,
    /// The list that opens beside it, over what `frame` says.
    pub(crate) submenu: PartStyle,
    /// What holds that list away from the first.
    pub(crate) beside: PartStyle,
    /// One row of a list.
    pub(crate) row: PartStyle,
    /// The keys written after the words of a row.
    pub(crate) keys: PartStyle,
    /// The arrow of a group.
    pub(crate) arrow: PartStyle,
    /// The line between two sets of rows.
    pub(crate) separator: PartStyle,
    /// The words of an entry of a menu of the library.
    pub(crate) offer: PartStyle,
}

/// The parts of the menus.
pub(crate) fn menu(cx: &App) -> Menu {
    let sheet = sheet(cx);
    // The table is written for the text the program starts with.
    let by = theme::text_small(cx) / (theme::TEXT_SIZE - 1.0);
    let part = |name| grown(sheet.part(name, &[]), by);
    Menu {
        frame: part("menu.frame"),
        main: part("menu.main"),
        submenu: part("menu.submenu"),
        beside: part("menu.beside"),
        row: part("menu.row"),
        keys: part("menu.keys"),
        arrow: part("menu.arrow"),
        separator: part("menu.separator"),
        offer: part("menu.offer"),
    }
}

/// A part with its spaces and letters grown by `by`, each taken to a whole number, so that lists
/// that stand side by side have their rows level. Widths and heights stay.
fn grown(mut part: PartStyle, by: f32) -> PartStyle {
    let Sides {
        top,
        right,
        bottom,
        left,
    } = &mut part.margin;
    let margins = [top, right, bottom, left];
    let Sides {
        top,
        right,
        bottom,
        left,
    } = &mut part.padding;
    let paddings = [top, right, bottom, left];
    for units in margins
        .into_iter()
        .chain(paddings)
        .chain([&mut part.gap, &mut part.text_size])
    {
        *units = units.map(|units| (units * by).round());
    }
    part
}

/// The parts of the title strip.
pub(crate) struct TitleStrip {
    /// One button with a symbol: the main menu, back, forward and the settings.
    pub(crate) button: PartStyle,
    /// Minimize, maximize or close.
    pub(crate) window_button: PartStyle,
    /// The square of the logo.
    pub(crate) logo: PartStyle,
}

/// The parts of the title strip.
pub(crate) fn title_strip(cx: &App) -> TitleStrip {
    let sheet = sheet(cx);
    let part = |name| sheet.part(name, &[]);
    TitleStrip {
        button: part("title_strip.button"),
        window_button: part("title_strip.window_button"),
        logo: part("title_strip.logo"),
    }
}

/// The parts of the status bar and of the panel the version opens from it.
pub(crate) struct StatusBar {
    /// The bar itself.
    pub(crate) bar: PartStyle,
    /// The version in the bar.
    pub(crate) version: PartStyle,
    /// The dot before it.
    pub(crate) mark: PartStyle,
    /// The panel the version opens.
    pub(crate) panel: PartStyle,
    /// The line of that panel that says where the check stands.
    pub(crate) state: PartStyle,
    /// The bar of that panel that fills while a version is downloaded.
    pub(crate) progress: PartStyle,
    /// The button of that panel that checks.
    pub(crate) check: PartStyle,
}

/// The parts of the status bar.
pub(crate) fn status_bar(cx: &App) -> StatusBar {
    let sheet = sheet(cx);
    let part = |name| sheet.part(name, &[]);
    StatusBar {
        bar: part("status_bar.bar"),
        version: part("status_bar.version"),
        mark: part("status_bar.mark"),
        panel: part("status_bar.panel"),
        state: part("status_bar.state"),
        progress: part("status_bar.progress"),
        check: part("status_bar.check"),
    }
}

/// The parts of a page.
pub(crate) struct Page {
    /// The column of a page. The chat takes its room at the sides from it.
    pub(crate) column: PartStyle,
    /// The head over the column, with the name of the view.
    pub(crate) header: PartStyle,
}

/// The parts of a page in a window that is `wide`.
pub(crate) fn page(wide: Pixels, cx: &App) -> Page {
    let sheet = sheet(cx);
    let variants: &[&str] = if wide < px(theme::NARROW_WINDOW) {
        &["narrow"]
    } else {
        &[]
    };
    let part = |name| sheet.part(name, variants);
    Page {
        column: part("page.column"),
        header: part("page.header"),
    }
}

/// The parts of the chat.
pub(crate) struct Chat {
    /// The column of the messages.
    pub(crate) feed: PartStyle,
    /// One message.
    pub(crate) message: PartStyle,
    /// The box of the field with the line under it.
    pub(crate) composer: PartStyle,
    /// The box that holds the words and the button.
    pub(crate) field: PartStyle,
    /// The button that sends.
    pub(crate) send: PartStyle,
}

/// The parts of the chat.
pub(crate) fn chat(cx: &App) -> Chat {
    let sheet = sheet(cx);
    let part = |name| sheet.part(name, &[]);
    Chat {
        feed: part("chat.feed"),
        message: part("chat.message"),
        composer: part("chat.composer"),
        field: part("chat.field"),
        send: part("chat.send"),
    }
}

/// An element that takes what the table says of a part.
pub(crate) trait StyledBy: Styled {
    /// Puts every property that is set on the element. The others stay as the element has them.
    fn styled_by(mut self, part: &PartStyle) -> Self {
        fn set<L: From<gpui::Pixels>>(place: &mut Option<L>, units: Option<f32>) {
            if let Some(units) = units {
                *place = Some(px(units).into());
            }
        }

        let style = self.style();
        set(&mut style.margin.top, part.margin.top);
        set(&mut style.margin.right, part.margin.right);
        set(&mut style.margin.bottom, part.margin.bottom);
        set(&mut style.margin.left, part.margin.left);
        set(&mut style.padding.top, part.padding.top);
        set(&mut style.padding.right, part.padding.right);
        set(&mut style.padding.bottom, part.padding.bottom);
        set(&mut style.padding.left, part.padding.left);
        set(&mut style.gap.width, part.gap);
        set(&mut style.gap.height, part.gap);
        set(&mut style.text.font_size, part.text_size);
        set(&mut style.size.width, part.width);
        set(&mut style.size.height, part.height);
        set(&mut style.min_size.width, part.min_width);
        set(&mut style.min_size.height, part.min_height);
        set(&mut style.max_size.width, part.max_width);
        set(&mut style.max_size.height, part.max_height);
        self
    }
}

impl<E: Styled> StyledBy for E {}

/// The table of the project, read again whenever it is saved.
#[cfg(feature = "devtools")]
mod followed {
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::time::Duration;

    use cronus_core::kept_file::{Stamp, stamp};
    use cronus_style::Sheet;
    use gpui::{App, Global};

    use super::NAMES;

    /// How often the file is looked at for a change.
    const CHECK_EVERY: Duration = Duration::from_millis(500);

    struct Followed {
        path: PathBuf,
        /// The state that was last read.
        seen: Stamp,
        /// The last one without a fault; nothing before the first change.
        sheet: Option<Sheet>,
    }

    impl Global for Followed {}

    /// The table as it was last saved without a fault, if it was changed since the start.
    pub(super) fn sheet(cx: &App) -> Option<&Sheet> {
        cx.try_global::<Followed>()?.sheet.as_ref()
    }

    /// Goes on looking for changes of the table at `path`, and takes them up.
    pub(crate) fn follow(cx: &mut App, path: impl Into<PathBuf>) {
        cx.set_global(Followed {
            path: path.into(),
            // Read at once: the program may have been built before the last change.
            seen: None,
            sheet: None,
        });
        look(cx);
        cx.spawn(async move |cx| {
            loop {
                cx.background_executor().timer(CHECK_EVERY).await;
                cx.update(look);
            }
        })
        .detach();
    }

    /// Reads the table again when it was saved. One with a fault keeps the last one in force.
    fn look(cx: &mut App) {
        let Some(followed) = cx.try_global::<Followed>() else {
            return;
        };
        let seen = stamp(&followed.path);
        if followed.seen == seen {
            return;
        }
        let read = read(&followed.path);

        let followed = cx.global_mut::<Followed>();
        followed.seen = seen;
        match read {
            Ok(sheet) => {
                tracing::info!("the style table is in force as it was saved");
                followed.sheet = Some(sheet);
                cx.refresh_windows();
            }
            Err(error) => {
                // With the line right after the path, so that a terminal can open it there.
                let fault = format!("{}:{error}", followed.path.display());
                tracing::error!(%fault, "the style table is not taken up; the last good one stays");
            }
        }
    }

    fn read(path: &Path) -> Result<Sheet, String> {
        let text = fs::read_to_string(path).map_err(|error| format!(" {error}"))?;
        Sheet::read(&text, NAMES).map_err(|error| error.to_string())
    }
}

#[cfg(test)]
mod tests {
    use cronus_style::{Names, Sheet};
    use gpui::{Styled as _, TestAppContext, div, px};

    use super::{
        BUILT, StyledBy as _, card, chat, command_palette, dialog, menu, page, panel, status_bar,
        tabs, title_strip,
    };
    use crate::interface::{self, TabsPlace};
    use crate::theme;

    #[gpui::test]
    fn the_table_of_the_program_shapes_the_strip_at_every_place(cx: &mut TestAppContext) {
        assert_ne!(*BUILT, Sheet::default());
        cx.update(|cx| {
            for place in TabsPlace::ALL {
                let tabs = tabs(place, cx);
                assert!(tabs.tab.height.is_some(), "{place:?}");
                // The place beside a column is counted from its width; a row is as wide as the
                // window.
                let column = matches!(place, TabsPlace::Left | TabsPlace::Right);
                assert_eq!(tabs.strip.width.is_some(), column, "{place:?}");
            }
        });
    }

    #[gpui::test]
    fn the_table_of_the_program_shapes_the_side_panel(cx: &mut TestAppContext) {
        cx.update(|cx| {
            let panel = panel(cx);
            assert!(panel.grip.width.is_some());
            assert!(panel.entry.height.is_some());
            // Read as numbers by the code, not put on an element.
            assert!(panel.picture.width.is_some() && panel.note.text_size.is_some());
            assert!(panel.glyph.text_size.is_some() && panel.list.gap.is_some());
        });
    }

    #[gpui::test]
    fn the_table_of_the_program_shapes_the_cards(cx: &mut TestAppContext) {
        cx.update(|cx| {
            let card = card(cx);
            assert!(card.frame.padding.left.is_some() && card.frame.gap.is_some());
            // Read as numbers by the code, not put on an element.
            assert!(card.beside.width.is_some() && card.picture.width.is_some());
            assert!(card.choice.padding.left.is_some() && card.preview_half.padding.left.is_some());
            assert!(card.preview_bar.height.is_some());
        });
    }

    #[gpui::test]
    fn the_table_of_the_program_shapes_the_dialogs(cx: &mut TestAppContext) {
        cx.update(|cx| {
            let dialog = dialog(cx);
            assert!(dialog.frame.width.is_some() && dialog.frame.padding.left.is_some());
            assert!(dialog.body.gap.is_some());
            // Read as a number by the code, not put on an element.
            assert!(dialog.trouble.text_size.is_some());
        });
    }

    #[gpui::test]
    fn the_table_of_the_program_shapes_the_command_palette(cx: &mut TestAppContext) {
        cx.update(|cx| {
            let palette = command_palette(cx);
            // Read as numbers by the code, which counts the place and the list from them.
            assert!(palette.frame.width.is_some());
            assert!(palette.field.height.is_some() && palette.row.height.is_some());
            assert!(palette.glyph.text_size.is_some());
        });
    }

    #[gpui::test]
    fn the_table_of_the_program_shapes_the_two_strips(cx: &mut TestAppContext) {
        cx.update(|cx| {
            let title = title_strip(cx);
            assert!(title.window_button.width.is_some() && title.logo.width.is_some());
            // Read as numbers by the code, which draws the symbols with them.
            assert!(title.button.text_size.is_some() && title.window_button.text_size.is_some());
            let bar = status_bar(cx);
            assert!(bar.panel.width.is_some() && bar.check.height.is_some());
            assert!(bar.version.gap.is_some() && bar.mark.width.is_some());
            assert!(bar.progress.height.is_some());
        });
    }

    #[gpui::test]
    fn the_table_of_the_program_shapes_the_pages(cx: &mut TestAppContext) {
        cx.update(|cx| {
            let wide = page(px(theme::NARROW_WINDOW), cx).column;
            let narrow = page(px(theme::NARROW_WINDOW - 1.0), cx).column;
            assert!(wide.padding.left.is_some() && wide.gap.is_some());
            // A narrow window says what differs and keeps the rest.
            assert!(narrow.padding.left < wide.padding.left);
            assert_eq!(narrow.padding.top, wide.padding.top);
            assert_eq!(narrow.gap, wide.gap);
        });
    }

    #[gpui::test]
    fn the_table_of_the_program_shapes_the_chat(cx: &mut TestAppContext) {
        cx.update(|cx| {
            let chat = chat(cx);
            assert!(chat.feed.gap.is_some() && chat.message.padding.left.is_some());
            // The sides of the column are those of a page.
            assert!(chat.feed.padding.left.is_none() && chat.feed.padding.right.is_none());
            // Read as numbers by the code, which counts the place of a line of words from them.
            assert!(chat.send.height.is_some() && chat.send.text_size.is_some());
            assert!(chat.field.padding.left.is_some() && chat.composer.gap.is_some());
        });
    }

    #[gpui::test]
    fn the_table_of_the_program_shapes_the_menus(cx: &mut TestAppContext) {
        cx.update(|cx| {
            let menu = menu(cx);
            // Read as numbers by the code, which counts the height of a list from them.
            assert!(menu.frame.padding.left.is_some() && menu.frame.gap.is_some());
            assert!(menu.row.height.is_some() && menu.separator.height.is_some());
            assert!(menu.arrow.text_size.is_some());
            assert!(menu.main.min_width.is_some() && menu.submenu.min_width.is_some());
        });
    }

    #[gpui::test]
    fn the_spaces_of_a_menu_grow_with_the_text_and_its_widths_stay(cx: &mut TestAppContext) {
        let folder = std::env::temp_dir().join(format!("cronus-menu-text-{}", std::process::id()));
        let file = folder.join("interface.ron");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(&file, "(text: (size: 16))").unwrap();
        cx.update(|cx| {
            let ordinary = menu(cx);
            interface::start(cx, Some(file.clone()));
            let large = menu(cx);

            // The text of a menu is one less than the text of the application.
            let by = 15.0 / (theme::TEXT_SIZE - 1.0);
            let written = |name| BUILT.part(name, &[]);
            let padding = written("menu.row").padding.left.unwrap();
            let arrow = written("menu.arrow").text_size.unwrap();
            assert_eq!(ordinary.row.padding.left, Some(padding));
            assert_eq!(large.row.padding.left, Some((padding * by).round()));
            assert_eq!(large.arrow.text_size, Some((arrow * by).round()));
            assert_eq!(large.row.height, ordinary.row.height);
            assert_eq!(large.main.min_width, ordinary.main.min_width);
        });
        std::fs::remove_file(&file).unwrap();
    }

    #[test]
    fn every_property_goes_on_the_element_and_the_rest_stays() {
        let names = Names {
            parts: &["part"],
            variants: &[],
        };
        let part = |text| Sheet::read(text, names).unwrap().part("part", &[]);

        let whole = part(
            "(part: (margin: [1, 2, 3, 4], padding: [5, 6, 7, 8], gap: 9, text_size: 16, width: 10, \
             height: 11, min_width: 12, min_height: 13, max_width: 14, max_height: 15))",
        );
        let mut expected = div()
            .mt(px(1.0))
            .mr(px(2.0))
            .mb(px(3.0))
            .ml(px(4.0))
            .pt(px(5.0))
            .pr(px(6.0))
            .pb(px(7.0))
            .pl(px(8.0))
            .gap(px(9.0))
            .text_size(px(16.0))
            .w(px(10.0))
            .h(px(11.0))
            .min_w(px(12.0))
            .min_h(px(13.0))
            .max_w(px(14.0))
            .max_h(px(15.0));
        assert_eq!(div().styled_by(&whole).style(), expected.style());

        let mut element = div()
            .p(px(1.0))
            .w(px(2.0))
            .styled_by(&part("(part: (padding_left: 8))"));
        let mut expected = div().p(px(1.0)).pl(px(8.0)).w(px(2.0));
        assert_eq!(element.style(), expected.style());
    }

    #[cfg(feature = "devtools")]
    mod followed {
        use std::time::Duration;
        use std::{env, fs, process};

        use gpui::{Pixels, TestAppContext, VisualTestContext, px};

        use crate::commands::{Run, SETTINGS_OPEN};
        use crate::sheet::follow;
        use crate::shell::Shell;
        use crate::tests::Log;
        use crate::{commands, kit, shortcuts};

        /// The height of the home tab, and the space before its picture.
        fn home(window: &mut VisualTestContext) -> (Pixels, Pixels) {
            let tab = window.debug_bounds("tab-pinned").unwrap();
            let name = window.debug_bounds("tab-name-pinned").unwrap();
            (tab.size.height, name.left() - tab.left())
        }

        #[gpui::test]
        fn the_window_follows_the_table_as_it_is_saved(cx: &mut TestAppContext) {
            let table = env::temp_dir().join(format!("cronus-style-{}.ron", process::id()));
            let save = |window: &mut VisualTestContext, text: &str| {
                fs::write(&table, text).unwrap();
                window.executor().advance_clock(Duration::from_secs(1));
                window.run_until_parked();
            };
            fs::write(&table, "(tabs: (tab: (height: 30)))").unwrap();
            cx.update(|cx| {
                kit::init(cx);
                commands::start(cx);
                shortcuts::bind(cx);
                follow(cx, &table);
            });
            let (_, window) = cx.add_window_view(|window, cx| Shell::new("0.1.0", window, cx));

            // The table was saved after the program had been built.
            let (height, bare) = home(window);
            assert_eq!(height, px(30.0));

            save(window, "(tabs: (tab: (height: 44, padding_left: 20)))");
            assert_eq!(home(window), (px(44.0), bare + px(20.0)));

            // A fault changes nothing and is told with its line.
            let log = Log::record(|| save(window, "(tabs: (\ntab: (hight: 50),\n))"));
            assert_eq!(home(window), (px(44.0), bare + px(20.0)));
            assert!(log.contains("ERROR") && log.contains(".ron:2:"), "{log}");
            assert!(log.contains("`hight` is not known"), "{log}");

            save(window, "(tabs: (tab: (height: 50)))");
            assert_eq!(home(window), (px(50.0), bare));

            save(window, "(side_panel: (entry: (height: 40)))");
            let entry = window.debug_bounds("feature-Chat").unwrap();
            assert_eq!(entry.size.height, px(40.0));
            save(window, "(tabs: (tab: (height: 50)))");

            // Without the file the last one stays.
            fs::remove_file(&table).unwrap();
            window.executor().advance_clock(Duration::from_secs(1));
            window.run_until_parked();
            assert_eq!(home(window), (px(50.0), bare));

            // The cards of the settings follow it too.
            save(window, "(card: (frame: (padding: 40)))");
            window.dispatch_action(Run::new(SETTINGS_OPEN.name));
            window.run_until_parked();
            let card = window.debug_bounds("settings-card").unwrap();
            let heading = window.debug_bounds("text:Language").unwrap();
            // The line of the card and the room inside it.
            assert_eq!(heading.left() - card.left(), px(41.0));
            fs::remove_file(&table).unwrap();
        }
    }
}

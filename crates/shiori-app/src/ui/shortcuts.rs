//! The keyboard shortcuts sheet (Ctrl+/ and the app menu).
//!
//! The sheet names actions, not keys: each key is looked up in the keymap
//! that `run` registered, so changing a binding there changes the sheet too
//! and the two can never disagree.

use gpui::{
    Action, App, InteractiveElement as _, ParentElement, StatefulInteractiveElement as _, Styled,
    Window, div, px,
};
use gpui_component::kbd::Kbd;
use gpui_component::{ActiveTheme as _, StyledExt as _, WindowExt as _, h_flex, v_flex};

use super::{
    About, GoBack, GoForward, OpenPalette, PlayNext, PlayRandom, Quit, ShowShortcuts, Undo,
};
use super::{Synchronize, ToggleInspector, anime_view, pages};

struct Group {
    title: &'static str,
    /// The key context the bindings were registered in; `None` for the ones
    /// that work anywhere.
    context: Option<&'static str>,
    items: Vec<(&'static str, Box<dyn Action>)>,
}

fn groups() -> Vec<Group> {
    vec![
        Group {
            title: "Anywhere",
            context: None,
            items: vec![
                ("Find, run or search", Box::new(OpenPalette)),
                ("Undo the last list edit", Box::new(Undo)),
                ("Synchronize", Box::new(Synchronize)),
                ("Play next episode", Box::new(PlayNext)),
                ("Play random anime", Box::new(PlayRandom)),
                ("Show or hide the inspector", Box::new(ToggleInspector)),
                ("Back", Box::new(GoBack)),
                ("Forward", Box::new(GoForward)),
                ("Keyboard shortcuts", Box::new(ShowShortcuts)),
                ("About", Box::new(About)),
                ("Quit", Box::new(Quit)),
            ],
        },
        Group {
            title: "In a list",
            context: Some("AnimeView"),
            items: vec![
                ("One more episode watched", Box::new(anime_view::Increment)),
                ("One episode less", Box::new(anime_view::Decrement)),
                (
                    "Open the selected anime",
                    Box::new(anime_view::OpenSelected),
                ),
            ],
        },
        Group {
            title: "In the library",
            context: Some(pages::library::CONTEXT),
            items: vec![
                ("Open", Box::new(pages::library::OpenItem)),
                ("Rename", Box::new(pages::library::RenameItem)),
                ("Move to trash", Box::new(pages::library::DeleteItem)),
            ],
        },
    ]
}

pub fn open(window: &mut Window, cx: &mut App) {
    window.open_dialog(cx, |dialog, window, cx| {
        let muted = cx.theme().muted_foreground;
        let row = |label: &'static str, key: Option<Kbd>| {
            h_flex()
                .justify_between()
                .gap_4()
                .py_0p5()
                .child(div().text_sm().child(label))
                .children(key)
        };
        let sections = groups().into_iter().map(|group| {
            v_flex()
                .gap_0p5()
                .child(
                    div()
                        .text_xs()
                        .font_semibold()
                        .text_color(muted)
                        .pb_1()
                        .child(group.title),
                )
                .children(group.items.into_iter().filter_map(|(label, action)| {
                    // An action with no binding has nothing to teach here.
                    Kbd::binding_for_action(action.as_ref(), group.context, window)
                        .map(|key| row(label, Some(key)))
                }))
        });
        // Not a key binding, so not in the keymap, but nobody guesses it.
        let mouse = v_flex()
            .gap_0p5()
            .child(
                div()
                    .text_xs()
                    .font_semibold()
                    .text_color(muted)
                    .pb_1()
                    .child("Mouse"),
            )
            .child(
                row("Back and forward", None)
                    .child(div().text_sm().text_color(muted).child("Side buttons")),
            )
            .child(
                row("Select several", None).child(
                    div()
                        .text_sm()
                        .text_color(muted)
                        .child("Ctrl or Shift + click"),
                ),
            );
        dialog.title("Keyboard shortcuts").w(px(420.)).child(
            // The sheet is taller than a short window; it scrolls rather
            // than pushing the dialog off screen.
            v_flex()
                .id("shortcuts")
                .max_h(window.viewport_size().height * 0.7)
                .overflow_y_scroll()
                .gap_4()
                .children(sections)
                .child(mouse),
        )
    });
}

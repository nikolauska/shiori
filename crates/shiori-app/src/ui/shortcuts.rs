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
use shiori_app::t;

use super::{
    About, GoBack, GoForward, OpenPalette, PlayNext, PlayRandom, Quit, ShowShortcuts, Undo,
};
use super::{Synchronize, ToggleInspector, anime_view, pages};

struct Group {
    title: String,
    /// The key context the bindings were registered in; `None` for the ones
    /// that work anywhere.
    context: Option<&'static str>,
    items: Vec<(String, Box<dyn Action>)>,
}

fn groups() -> Vec<Group> {
    vec![
        Group {
            title: t!("shortcuts-group-anywhere"),
            context: None,
            items: vec![
                (t!("shortcut-find"), Box::new(OpenPalette)),
                (t!("shortcut-undo"), Box::new(Undo)),
                (t!("shortcut-sync"), Box::new(Synchronize)),
                (t!("shortcut-play-next"), Box::new(PlayNext)),
                (t!("shortcut-play-random"), Box::new(PlayRandom)),
                (t!("shortcut-inspector"), Box::new(ToggleInspector)),
                (t!("shortcut-back"), Box::new(GoBack)),
                (t!("shortcut-forward"), Box::new(GoForward)),
                (t!("shortcut-shortcuts"), Box::new(ShowShortcuts)),
                (t!("shortcut-about"), Box::new(About)),
                (t!("shortcut-quit"), Box::new(Quit)),
            ],
        },
        Group {
            title: t!("shortcuts-group-in-list"),
            context: Some("AnimeView"),
            items: vec![
                (t!("shortcut-increment"), Box::new(anime_view::Increment)),
                (t!("shortcut-decrement"), Box::new(anime_view::Decrement)),
                (
                    t!("shortcut-open-selected"),
                    Box::new(anime_view::OpenSelected),
                ),
            ],
        },
        Group {
            title: t!("shortcuts-group-in-library"),
            context: Some(pages::library::CONTEXT),
            items: vec![
                (t!("shortcut-open"), Box::new(pages::library::OpenItem)),
                (t!("shortcut-rename"), Box::new(pages::library::RenameItem)),
                (t!("shortcut-trash"), Box::new(pages::library::DeleteItem)),
            ],
        },
    ]
}

pub fn open(window: &mut Window, cx: &mut App) {
    window.open_dialog(cx, |dialog, window, cx| {
        let muted = cx.theme().muted_foreground;
        let row = |label: String, key: Option<Kbd>| {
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
                    .child(t!("shortcuts-mouse")),
            )
            .child(
                row(t!("shortcuts-back-forward"), None).child(
                    div()
                        .text_sm()
                        .text_color(muted)
                        .child(t!("shortcuts-side-buttons")),
                ),
            )
            .child(
                row(t!("shortcuts-select-several"), None).child(
                    div()
                        .text_sm()
                        .text_color(muted)
                        .child(t!("shortcuts-ctrl-click")),
                ),
            );
        dialog.title(t!("shortcut-shortcuts")).w(px(420.)).child(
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

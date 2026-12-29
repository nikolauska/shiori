//! The main window: sidebar, the current page, the inspector and the
//! status line (decision I22).

use gpui::{
    AnyElement, Context, Entity, FontWeight, IntoElement, MouseButton, NavigationDirection,
    ParentElement, PathPromptOptions, Render, SharedString, Styled, Subscription, Window, div, img,
    prelude::*, px,
};
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::menu::{DropdownMenu as _, PopupMenu, PopupMenuItem};
use gpui_component::notification::Notification;
use gpui_component::resizable::{ResizableState, h_resizable, resizable_panel};
use gpui_component::{
    ActiveTheme as _, Icon, IconName, Sizable as _, StyledExt as _, WindowExt as _, h_flex, v_flex,
};
use shiori_app::t;
use shiori_core::entry::is_in_list;
use shiori_core::{ListStatus, ServiceId};

use shiori_app::home::continue_watching;

use super::icons::AppIcon;
use super::inspector::Inspector;
use super::library::PlayChoice;
use super::model::{Model, UiRequest};
use super::now_playing;
use super::pages::{self, Page};
use super::palette::Palette;
use super::{
    About, GoBack, GoForward, OpenPalette, PlayNext, PlayRandom, ShowShortcuts, Synchronize,
    ToggleInspector, Undo, palette, shortcuts, style,
};

/// Below this window width the inspector does not fit beside the list, and
/// an opened anime takes the whole page instead.
const NARROW: f32 = 1000.;
const SIDEBAR_WIDTH: f32 = 220.;

pub struct MainWindow {
    model: Entity<Model>,
    page: Page,
    back: Vec<Page>,
    forward: Vec<Page>,
    pages: pages::Pages,
    /// Listens to the open command palette; replaced each time it opens.
    palette: Option<Subscription>,
    inspector: Entity<Inspector>,
    split: Entity<ResizableState>,
    _subscriptions: Vec<Subscription>,
}

impl MainWindow {
    pub fn new(model: Entity<Model>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut subscriptions = vec![
            cx.observe(&model, |_, _, cx| cx.notify()),
            cx.subscribe_in(
                &model,
                window,
                |this, _, request: &UiRequest, window, cx| match request {
                    &UiRequest::OpenAnime(id) => this.open_anime(id, window, cx),
                    &UiRequest::ShowNowPlaying(id) => {
                        this.open_anime(id, window, cx);
                        this.inspector
                            .update(cx, |inspector, cx| inspector.show_now_playing(cx));
                    }
                    UiRequest::Saved {
                        title,
                        detail,
                        folder,
                    } => {
                        let folder = folder.clone();
                        let notification = Notification::success(detail.clone())
                            .title(title.clone())
                            .action(move |_, _, _| {
                                let folder = folder.clone();
                                Button::new("show-folder")
                                    .small()
                                    .icon(IconName::FolderOpen)
                                    .label(t!("main-show-folder"))
                                    .on_click(move |_, _, cx| cx.open_with_system(&folder))
                            })
                            // An action keeps a notification up until it is
                            // closed; a saved file is no reason to.
                            .autohide(true);
                        window.push_notification(notification, cx);
                    }
                    UiRequest::UpdateAvailable => this.show_update_notice(window, cx),
                },
            ),
            cx.observe_window_bounds(window, |this, window, cx| {
                let geometry = super::geometry_of(window);
                this.model.update(cx, |model, cx| {
                    if model.session.main_window != geometry {
                        model.session.main_window = geometry;
                        model.session_changed(cx);
                    }
                });
            }),
        ];
        let pages = pages::Pages::new(&model, window, cx);
        subscriptions.push(cx.subscribe(&pages.seasons, |_, _, _: &(), cx| cx.notify()));
        let inspector = cx.new(|cx| Inspector::new(model.clone(), window, cx));
        // A release found while the window was closed to the tray. Deferred,
        // since notifications go to the window's root, which is set up after
        // this view.
        cx.defer_in(window, |this, window, cx| {
            this.show_update_notice(window, cx)
        });
        Self {
            model,
            page: Page::AnimeList(Some(ListStatus::Watching)),
            back: Vec::new(),
            forward: Vec::new(),
            pages,
            palette: None,
            inspector,
            split: cx.new(|_| ResizableState::default()),
            _subscriptions: subscriptions,
        }
    }

    /// Says that a newer Shiori is out, once per release.
    fn show_update_notice(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let release = self.model.update(cx, |model, _| {
            if model.update_noticed {
                return None;
            }
            model.update_noticed = true;
            model.update.clone()
        });
        let Some(release) = release else {
            return;
        };
        let page = release.page.clone();
        // The release page has the notes and every download, so the notice
        // only has to say what came out and point there.
        let notification = Notification::info(t!("main-update-detail"))
            .title(t!(
                "main-update-title",
                version = release.version.to_string()
            ))
            .action(move |_, _, _| {
                let page = page.clone();
                Button::new("open-release")
                    .small()
                    .icon(IconName::ExternalLink)
                    .label(t!("main-download"))
                    .on_click(move |_, _, cx| cx.open_url(&page))
            });
        window.push_notification(notification, cx);
    }

    fn navigate(&mut self, page: Page, cx: &mut Context<Self>) {
        if page == self.page {
            return;
        }
        self.back.push(std::mem::replace(&mut self.page, page));
        self.forward.clear();
        self.show(cx);
    }

    fn go_back(&mut self, _: &GoBack, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(page) = self.back.pop() {
            self.forward.push(std::mem::replace(&mut self.page, page));
            self.show(cx);
        }
    }

    fn go_forward(&mut self, _: &GoForward, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(page) = self.forward.pop() {
            self.back.push(std::mem::replace(&mut self.page, page));
            self.show(cx);
        }
    }

    /// Where the full anime page's back button goes, named so the user
    /// knows what they return to.
    fn back_label(&self) -> SharedString {
        match self.back.last() {
            Some(Page::Home) => t!("home-title").into(),
            Some(Page::Search) => t!("search-title").into(),
            Some(Page::AnimeList(Some(status))) => pages::status_label(*status).into(),
            Some(Page::AnimeList(None)) => t!("main-list").into(),
            Some(Page::History) => t!("history-title").into(),
            Some(Page::Statistics) => t!("stats-title").into(),
            Some(Page::Seasons) => t!("seasons").into(),
            Some(Page::Library) => t!("library-title").into(),
            Some(Page::Anime(_)) | None => t!("shortcut-back").into(),
        }
    }

    /// The full anime page covers the list, so it needs a way out that does
    /// not depend on knowing Alt+Left or the mouse's back button.
    fn render_anime_page(&self, cx: &mut Context<Self>) -> AnyElement {
        v_flex()
            .size_full()
            .child(
                h_flex().px_2().pt_2().child(
                    Button::new("anime-page-back")
                        .small()
                        .ghost()
                        .icon(IconName::ChevronLeft)
                        .label(self.back_label())
                        .tooltip(t!("main-back-tip"))
                        .on_click(
                            cx.listener(|this, _, window, cx| this.go_back(&GoBack, window, cx)),
                        ),
                ),
            )
            .child(div().flex_1().min_h_0().child(self.inspector.clone()))
            .into_any_element()
    }

    fn show(&mut self, cx: &mut Context<Self>) {
        if self.page == Page::Seasons {
            self.pages.seasons.update(cx, |page, cx| page.show(cx));
        }
        if self.page == Page::Library {
            self.model
                .update(cx, |model, cx| model.scan_library_once(cx));
        }
        if let Page::AnimeList(status) = self.page {
            self.pages
                .list
                .update(cx, |list, cx| list.set_status(status, cx));
        }
        cx.notify();
    }

    fn inspector_beside(&self, window: &Window, cx: &Context<Self>) -> bool {
        f32::from(window.viewport_size().width) >= NARROW
            && !self.model.read(cx).session.inspector_hidden
    }

    /// Shows an anime: beside the list when the inspector fits and is on,
    /// as a full page otherwise. From Home, the list of its status opens too,
    /// so the anime is seen among the others.
    fn open_anime(
        &mut self,
        id: shiori_core::AnimeId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.inspector_beside(window, cx) {
            self.navigate(Page::Anime(id), cx);
            return;
        }
        if matches!(self.page, Page::Home | Page::Anime(_)) {
            let status = self
                .model
                .read(cx)
                .state()
                .entries
                .get(&id)
                .filter(|e| is_in_list(Some(e)))
                .map(|e| e.status);
            self.navigate(Page::AnimeList(status), cx);
            self.pages
                .list
                .update(cx, |list, cx| list.reveal(id, window, cx));
        }
    }

    fn toggle_inspector(&mut self, _: &ToggleInspector, _: &mut Window, cx: &mut Context<Self>) {
        self.model.update(cx, |model, cx| {
            let hidden = !model.session.inspector_hidden;
            model.set_inspector_hidden(hidden, cx);
        });
    }

    fn open_palette(&mut self, _: &OpenPalette, window: &mut Window, cx: &mut Context<Self>) {
        let palette = cx.new(|cx| Palette::new(self.model.clone(), window, cx));
        self.palette = Some(cx.subscribe_in(
            &palette,
            window,
            |this, _, command: &palette::Command, window, cx| {
                window.close_dialog(cx);
                this.run_command(command.clone(), window, cx);
            },
        ));
        let view = palette.clone();
        window.open_dialog(cx, move |dialog, _, _| {
            dialog.w(px(560.)).p_2().child(view.clone())
        });
        let input = palette.read(cx).input();
        input.update(cx, |input, cx| input.focus(window, cx));
    }

    /// Runs what was picked in the command palette.
    fn run_command(
        &mut self,
        command: palette::Command,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        use palette::Command as C;
        match command {
            C::OpenAnime(id) => {
                // To the list the anime is in, so it is shown among its kind.
                let status = self
                    .model
                    .read(cx)
                    .state()
                    .entries
                    .get(&id)
                    .filter(|e| is_in_list(Some(e)))
                    .map(|e| e.status);
                self.navigate(Page::AnimeList(status), cx);
                self.pages
                    .list
                    .update(cx, |list, cx| list.reveal(id, window, cx));
                self.model.update(cx, |model, cx| model.open_anime(id, cx));
            }
            C::PlayNext(id) => self
                .model
                .update(cx, |model, cx| model.play(id, PlayChoice::Next, cx)),
            C::Increment(id) => self
                .model
                .update(cx, |model, cx| model.step_episode(id, 1, cx)),
            C::OpenFolder(id) => self
                .model
                .update(cx, |model, cx| model.open_anime_folder(id, cx)),
            C::Search(text) => {
                self.pages
                    .search
                    .update(cx, |page, cx| page.search(text, window, cx));
                self.navigate(Page::Search, cx);
            }
            C::Synchronize => self.synchronize(&Synchronize, window, cx),
            C::PlayRandom => self.play_random(&PlayRandom, window, cx),
            C::ToggleInspector => self.toggle_inspector(&ToggleInspector, window, cx),
            C::Undo => self.model.update(cx, |model, cx| model.undo(cx)),
            C::Shortcuts => shortcuts::open(window, cx),
            C::Settings => pages::settings::open(&self.model, window, cx),
            C::ScanLibrary => self.model.update(cx, |model, cx| model.scan_library(cx)),
            C::AddFolder => self.add_library_folder(window, cx),
            C::ExportMarkdown => self.export_markdown(window, cx),
            C::ExportMalXml => self.export_mal_xml(window, cx),
            C::About => self.about(&About, window, cx),
        }
    }

    fn undo(&mut self, _: &Undo, window: &mut Window, cx: &mut Context<Self>) {
        // gpui runs this binding even after a focused text box handled its
        // own Ctrl+Z, so typing would also take back a list edit.
        let typing = window
            .context_stack()
            .iter()
            .any(|context| context.contains("Input"));
        if !typing {
            self.model.update(cx, |model, cx| model.undo(cx));
        }
    }

    fn synchronize(&mut self, _: &Synchronize, _: &mut Window, cx: &mut Context<Self>) {
        self.model.update(cx, |model, cx| model.synchronize(cx));
    }

    fn play_next(&mut self, _: &PlayNext, _: &mut Window, cx: &mut Context<Self>) {
        self.model
            .update(cx, |model, cx| model.play_selected_next(cx));
    }

    fn play_random(&mut self, _: &PlayRandom, _: &mut Window, cx: &mut Context<Self>) {
        self.model
            .update(cx, |model, cx| model.play_random_anime(cx));
    }

    fn add_library_folder(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let paths = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: true,
            prompt: Some(t!("main-add-folder").into()),
        });
        let model = self.model.clone();
        cx.spawn_in(window, async move |_, cx| {
            if let Ok(Ok(Some(paths))) = paths.await {
                model.update(cx, |model, cx| model.add_library_folders(paths, cx));
            }
        })
        .detach();
    }

    fn about(&mut self, _: &About, window: &mut Window, cx: &mut Context<Self>) {
        window.open_alert_dialog(cx, |alert, _, _| {
            alert
                .title(format!("Shiori {}", env!("CARGO_PKG_VERSION")))
                .description(t!("main-about"))
        });
    }

    fn export_markdown(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let home = std::env::var_os("HOME")
            .or_else(|| std::env::var_os("USERPROFILE"))
            .map(std::path::PathBuf::from)
            .unwrap_or_default();
        let path = cx.prompt_for_new_path(&home, Some("anime-list.md"));
        let model = self.model.clone();
        cx.spawn_in(window, async move |_, cx| {
            if let Ok(Ok(Some(path))) = path.await {
                model.update(cx, |model, cx| model.export_markdown(path, cx));
            }
        })
        .detach();
    }

    fn export_mal_xml(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let home = std::env::var_os("HOME")
            .or_else(|| std::env::var_os("USERPROFILE"))
            .map(std::path::PathBuf::from)
            .unwrap_or_default();
        let path = cx.prompt_for_new_path(&home, Some("animelist.xml"));
        let model = self.model.clone();
        cx.spawn_in(window, async move |_, cx| {
            if let Ok(Ok(Some(path))) = path.await {
                model.update(cx, |model, cx| model.export_mal_xml(path, cx));
            }
        })
        .detach();
    }

    fn menu(
        model: Entity<Model>,
        view: gpui::WeakEntity<Self>,
        menu: PopupMenu,
        cx: &mut Context<PopupMenu>,
    ) -> PopupMenu {
        let settings = &model.read(cx).state().settings;
        let (sync_on, detection_on) = (settings.sync_enabled, settings.detection_enabled);
        let local = model.read(cx).state().is_local();
        let service = model.read(cx).service_name();
        let m = model.clone();
        let m2 = model.clone();
        let m3 = model.clone();
        let v1 = view.clone();
        let v2 = view.clone();
        // A local list has nothing to synchronize with; Synchronize
        // refreshes its anime data instead.
        let first = if local {
            t!("tray-refresh")
        } else {
            t!("main-sync-with", service = service)
        };
        let menu = menu
            .item(
                PopupMenuItem::new(first)
                    .on_click(move |_, _, cx| m.update(cx, |model, cx| model.synchronize(cx))),
            )
            .separator()
            .item(PopupMenuItem::new(t!("shortcut-play-next")).on_click({
                let m = model.clone();
                move |_, _, cx| m.update(cx, |model, cx| model.play_selected_next(cx))
            }))
            .item(PopupMenuItem::new(t!("shortcut-play-random")).on_click({
                let m = model.clone();
                move |_, _, cx| m.update(cx, |model, cx| model.play_random_anime(cx))
            }))
            .separator();
        let menu = if local {
            menu
        } else {
            menu.item(
                PopupMenuItem::new(t!("main-sync-enabled"))
                    .checked(sync_on)
                    .on_click(move |_, _, cx| {
                        m2.update(cx, |model, cx| {
                            model.toggle_setting(|s| s.sync_enabled = !s.sync_enabled, cx)
                        })
                    }),
            )
        };
        menu.item(
            PopupMenuItem::new(t!("tray-detection"))
                .checked(detection_on)
                .on_click(move |_, _, cx| {
                    m3.update(cx, |model, cx| {
                        model.toggle_setting(|s| s.detection_enabled = !s.detection_enabled, cx)
                    })
                }),
        )
        .separator()
        .item({
            let m = model.clone();
            PopupMenuItem::new(t!("menu-scan"))
                .on_click(move |_, _, cx| m.update(cx, |model, cx| model.scan_library(cx)))
        })
        .item({
            let v = view.clone();
            PopupMenuItem::new(t!("main-add-new-folder")).on_click(move |_, window, cx| {
                let _ = v.update(cx, |this, cx| this.add_library_folder(window, cx));
            })
        })
        .separator()
        .item(
            PopupMenuItem::new(t!("main-export-markdown")).on_click(move |_, window, cx| {
                let _ = v1.update(cx, |this, cx| this.export_markdown(window, cx));
            }),
        )
        .item({
            let v = view.clone();
            PopupMenuItem::new(t!("main-export-mal")).on_click(move |_, window, cx| {
                let _ = v.update(cx, |this, cx| this.export_mal_xml(window, cx));
            })
        })
        .separator()
        .item(
            PopupMenuItem::new(t!("main-settings"))
                .on_click(move |_, window, cx| pages::settings::open(&model, window, cx)),
        )
        .item(
            PopupMenuItem::new(t!("shortcut-shortcuts"))
                .on_click(|_, window, cx| shortcuts::open(window, cx)),
        )
        .item(
            PopupMenuItem::new(t!("shortcut-about")).on_click(move |_, window, cx| {
                let _ = v2.update(cx, |this, cx| this.about(&About, window, cx));
            }),
        )
    }

    /// Looks like the search box it replaced, so it is found where search
    /// always was, but opens the palette (decision I45).
    fn render_palette_button(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        h_flex()
            .id("palette-button")
            .gap_2()
            .px_2()
            .h(px(26.))
            .rounded_md()
            .border_1()
            .border_color(theme.input)
            .bg(theme.background)
            .text_sm()
            .text_color(theme.muted_foreground)
            .cursor_pointer()
            .hover(|b| b.bg(theme.secondary_hover))
            .child(Icon::new(IconName::Search).small())
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .child(t!("palette-find")),
            )
            .child(div().text_xs().child("Ctrl K"))
            .on_click(
                cx.listener(|this, _, window, cx| this.open_palette(&OpenPalette, window, cx)),
            )
    }

    fn render_sidebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.model.read(cx).state();
        let counts: Vec<usize> = ListStatus::SHOWN
            .iter()
            .map(|&status| {
                state
                    .entries
                    .values()
                    .filter(|e| e.status == status && is_in_list(Some(e)))
                    .count()
            })
            .collect();
        let new_count = continue_watching(state).len();
        let service = state.service.name();
        let username = match state.service {
            ServiceId::MyAnimeList => &state.accounts.myanimelist.username,
            _ => &state.accounts.anilist.username,
        };
        let local = state.is_local();
        let (who, how) = if local {
            (
                t!("main-on-this-computer"),
                super::list_location::backed_up(self.model.read(cx).last_backup),
            )
        } else if username.is_empty() {
            (
                t!("main-not-signed-in"),
                t!("main-add-service", service = service),
            )
        } else if state.signed_in {
            (username.clone(), t!("main-signed-in", service = service))
        } else {
            (username.clone(), service.to_owned())
        };
        let theme = cx.theme();
        let (muted, hover, active) = (
            theme.muted_foreground,
            theme.sidebar_accent,
            theme.sidebar_accent,
        );
        let current = self.page;
        let item = |id: &'static str,
                    icon: Icon,
                    label: SharedString,
                    page: Page,
                    suffix: Option<AnyElement>,
                    cx: &mut Context<Self>| {
            let selected = current == page;
            h_flex()
                .id(id)
                .gap_2()
                .px_2()
                .py_1()
                .rounded_md()
                .cursor_pointer()
                .when(selected, |item| {
                    item.bg(active).font_weight(FontWeight::SEMIBOLD)
                })
                .hover(|item| item.bg(hover))
                .child(icon.small())
                .child(div().flex_1().min_w_0().truncate().child(label))
                .children(suffix)
                .on_click(cx.listener(move |this, _, _, cx| this.navigate(page, cx)))
        };
        let count_label = |n: usize| {
            div()
                .text_xs()
                .text_color(muted)
                .child(n.to_string())
                .into_any_element()
        };
        let status_ids = [
            "watching",
            "completed",
            "on-hold",
            "dropped",
            "plan-to-watch",
        ];
        let mut statuses = Vec::new();
        for (i, (&status, count)) in ListStatus::SHOWN.iter().zip(counts).enumerate() {
            statuses.push(item(
                status_ids[i],
                Icon::new(super::icons::status_icon(status)),
                pages::status_label(status).into(),
                Page::AnimeList(Some(status)),
                Some(count_label(count)),
                cx,
            ));
        }
        let home_badge = (new_count > 0).then(|| {
            div()
                .px_2()
                .rounded_full()
                .text_xs()
                .font_semibold()
                .bg(style::accent_soft(cx))
                .text_color(style::accent(cx))
                .child(new_count.to_string())
                .into_any_element()
        });
        let menu_button = {
            let view = cx.entity().downgrade();
            let model = self.model.clone();
            Button::new("menu")
                .small()
                .ghost()
                .icon(IconName::Menu)
                .tooltip(t!("main-menu"))
                .dropdown_menu(move |menu, _, cx| Self::menu(model.clone(), view.clone(), menu, cx))
        };
        v_flex()
            .w(px(SIDEBAR_WIDTH))
            .flex_none()
            .h_full()
            .px_2()
            .py_3()
            .gap_0p5()
            .bg(cx.theme().sidebar)
            .border_r_1()
            .border_color(cx.theme().sidebar_border)
            .child(
                h_flex()
                    .gap_2()
                    .px_2()
                    .pb_3()
                    .child(img(style::logo()).size(px(20.)))
                    .child(div().font_bold().child("Shiori")),
            )
            .child(div().pb_2().child(self.render_palette_button(cx)))
            .child(item(
                "home",
                Icon::new(AppIcon::House),
                t!("home-title").into(),
                Page::Home,
                home_badge,
                cx,
            ))
            .child(item(
                "history",
                Icon::new(AppIcon::Clock),
                t!("history-title").into(),
                Page::History,
                None,
                cx,
            ))
            .child(item(
                "statistics",
                Icon::new(AppIcon::ChartColumn),
                t!("stats-title").into(),
                Page::Statistics,
                None,
                cx,
            ))
            .child(item(
                "library",
                Icon::new(IconName::Folder),
                t!("library-title").into(),
                Page::Library,
                None,
                cx,
            ))
            .child(item(
                "seasons",
                Icon::new(IconName::LayoutDashboard),
                t!("seasons").into(),
                Page::Seasons,
                None,
                cx,
            ))
            .child(
                div()
                    .px_2()
                    .pt_4()
                    .pb_1()
                    .text_xs()
                    .font_semibold()
                    .text_color(muted)
                    .child(t!("main-my-list")),
            )
            .children(statuses)
            .child(div().flex_1())
            .child(
                h_flex()
                    .gap_2()
                    .pt_2()
                    .border_t_1()
                    .border_color(cx.theme().sidebar_border)
                    .child(
                        div()
                            .size(px(26.))
                            .flex_none()
                            .rounded_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .map(|avatar| {
                                if local {
                                    avatar
                                        .bg(cx.theme().muted)
                                        .text_color(muted)
                                        .child(Icon::new(AppIcon::House).small())
                                } else {
                                    avatar.bg(style::gradient())
                                }
                            }),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .child(div().text_xs().font_semibold().truncate().child(who))
                            .child(div().text_xs().text_color(muted).truncate().child(how)),
                    )
                    .child(menu_button)
                    .child(
                        Button::new("settings")
                            .small()
                            .ghost()
                            .icon(IconName::Settings)
                            .tooltip(t!("menu-settings"))
                            .on_click(cx.listener(|this, _, window, cx| {
                                pages::settings::open(&this.model, window, cx)
                            })),
                    ),
            )
    }

    fn render_status_line(&self, cx: &mut Context<Self>) -> impl IntoElement {
        // Built first: it loads posters, which needs the context mutably.
        let playing = now_playing::view(&self.model, cx);
        let model = self.model.read(cx);
        let status = &model.status;
        let service = model.service_name();
        let local = model.state().is_local();
        let theme = cx.theme();
        let color = if status.is_error {
            theme.danger
        } else {
            theme.muted_foreground
        };
        let (dot, state) = if status.busy {
            (theme.warning, t!("main-synchronizing", service = service))
        } else if status.is_error {
            (theme.danger, t!("main-not-synchronized"))
        } else {
            (theme.success, service.to_string())
        };
        h_flex()
            .gap_3()
            .px_3()
            .py_1()
            .border_t_1()
            .border_color(theme.border)
            .bg(theme.sidebar)
            .text_xs()
            // While media is detected the bar shows it instead of the last
            // status message; the sync state stays on the right.
            .map(|bar| match playing {
                Some(playing) => bar.py_1p5().child(playing),
                None => bar.child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_color(color)
                        .child(status.text.clone()),
                ),
            })
            // Shown while media plays too, when the bar hides the message:
            // a wrong update by the tracker is the edit most worth undoing.
            .when(status.undoable, |bar| {
                bar.child(
                    Button::new("undo")
                        .xsmall()
                        .outline()
                        .label(t!("main-undo"))
                        .tooltip(t!("main-undo-tip", action = status.text.to_string()))
                        // A click means this button, wherever the focus is.
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.model.update(cx, |model, cx| model.undo(cx))
                        })),
                )
            })
            // A local list has no sync state, and the sidebar already says
            // where the list is, so only the refresh button stays.
            .when(!local, |bar| {
                bar.child(div().size(px(7.)).rounded_full().bg(dot))
                    .child(div().text_color(theme.muted_foreground).child(state))
            })
            .child(
                Button::new("sync")
                    .xsmall()
                    .ghost()
                    .icon(IconName::RefreshCw)
                    .tooltip(if local {
                        t!("main-refresh-tip")
                    } else {
                        t!("main-sync-tip", service = service)
                    })
                    .loading(status.busy)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.synchronize(&Synchronize, window, cx)
                    })),
            )
    }
}

impl Render for MainWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let beside = self.inspector_beside(window, cx)
            && (self.page != Page::Seasons || self.pages.seasons.read(cx).details());
        // A full page of an anime only makes sense while it cannot be shown
        // beside the list; once it can, go back to where the user was.
        let page = match self.page {
            Page::Anime(_) => self.render_anime_page(cx),
            page => self.pages.render(page, window, cx),
        };
        let width = self.model.read(cx).session.inspector_width.unwrap_or(320.);
        let model = self.model.clone();
        // With nothing selected the inspector would only ask for a
        // selection, so the list takes the whole width until there is one.
        let selected = self
            .model
            .read(cx)
            .selected
            .is_some_and(|id| self.model.read(cx).state().anime.contains_key(&id));
        let content: AnyElement = if beside && selected && !matches!(self.page, Page::Anime(_)) {
            h_resizable("main-split")
                .with_state(&self.split)
                .on_resize(move |state, _, cx| {
                    if let Some(width) = state.read(cx).sizes().get(1) {
                        let width = f32::from(*width);
                        model.update(cx, |model, cx| model.set_inspector_width(width, cx));
                    }
                })
                .child(resizable_panel().child(div().size_full().child(page)))
                .child(
                    resizable_panel()
                        .size(px(width))
                        .size_range(px(260.)..px(560.))
                        .child(
                            div()
                                .size_full()
                                .border_l_1()
                                .border_color(cx.theme().border)
                                .child(self.inspector.clone()),
                        ),
                )
                .into_any_element()
        } else {
            div().size_full().child(page).into_any_element()
        };
        v_flex()
            .size_full()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .on_action(cx.listener(Self::go_back))
            .on_action(cx.listener(Self::go_forward))
            // Mice with side buttons are how many people go back; without
            // this they did nothing anywhere in the app.
            .on_mouse_down(
                MouseButton::Navigate(NavigationDirection::Back),
                cx.listener(|this, _, window, cx| this.go_back(&GoBack, window, cx)),
            )
            .on_mouse_down(
                MouseButton::Navigate(NavigationDirection::Forward),
                cx.listener(|this, _, window, cx| this.go_forward(&GoForward, window, cx)),
            )
            .on_action(cx.listener(Self::synchronize))
            .on_action(cx.listener(Self::about))
            .on_action(cx.listener(Self::undo))
            .on_action(|_: &ShowShortcuts, window, cx| shortcuts::open(window, cx))
            .on_action(cx.listener(Self::toggle_inspector))
            .on_action(cx.listener(Self::open_palette))
            .on_action(cx.listener(Self::play_next))
            .on_action(cx.listener(Self::play_random))
            .child(
                h_flex()
                    .flex_1()
                    .min_h_0()
                    .child(self.render_sidebar(cx))
                    .child(div().flex_1().min_w_0().h_full().child(content)),
            )
            .child(self.render_status_line(cx))
    }
}

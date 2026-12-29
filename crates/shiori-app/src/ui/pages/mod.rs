//! The pages shown next to the sidebar.

mod history;
mod home;
pub mod library;
mod library_groups;
mod list;
mod search;
mod seasons;
pub mod settings;
mod stats;

use gpui::{AnyElement, AppContext as _, Context, Entity, IntoElement, Window, div};
use shiori_core::{AnimeId, ListStatus};

use super::main_window::MainWindow;
use super::model::Model;

pub use super::format::status_label;
pub use history::HistoryPage;
pub use home::HomePage;
pub use library::LibraryPage;
pub use list::ListPage;
pub use search::SearchPage;
pub use stats::StatsPage;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Home,
    Search,
    /// `None` shows every status.
    AnimeList(Option<ListStatus>),
    History,
    Statistics,
    Library,
    Seasons,
    /// One anime filling the page, when the inspector does not fit beside
    /// the list or is hidden.
    Anime(AnimeId),
}

pub struct Pages {
    pub home: Entity<HomePage>,
    pub list: Entity<ListPage>,
    pub history: Entity<HistoryPage>,
    pub library: Entity<LibraryPage>,
    pub search: Entity<SearchPage>,
    pub seasons: Entity<seasons::Seasons>,
    pub stats: Entity<StatsPage>,
}

impl Pages {
    pub fn new(model: &Entity<Model>, window: &mut Window, cx: &mut Context<MainWindow>) -> Self {
        Self {
            home: cx.new(|cx| HomePage::new(model.clone(), window, cx)),
            list: cx.new(|cx| ListPage::new(model.clone(), window, cx)),
            history: cx.new(|cx| HistoryPage::new(model.clone(), window, cx)),
            library: cx.new(|cx| LibraryPage::new(model.clone(), window, cx)),
            search: cx.new(|cx| SearchPage::new(model.clone(), window, cx)),
            seasons: cx.new(|cx| seasons::Seasons::new(model.clone(), cx)),
            stats: cx.new(|cx| StatsPage::new(model.clone(), window, cx)),
        }
    }

    pub fn render(&self, page: Page, _: &mut Window, _: &mut Context<MainWindow>) -> AnyElement {
        match page {
            Page::AnimeList(_) => self.list.clone().into_any_element(),
            Page::Search => self.search.clone().into_any_element(),
            Page::Seasons => self.seasons.clone().into_any_element(),
            Page::Home => self.home.clone().into_any_element(),
            Page::History => self.history.clone().into_any_element(),
            Page::Statistics => self.stats.clone().into_any_element(),
            Page::Library => self.library.clone().into_any_element(),
            // The main window draws the inspector for this page itself.
            Page::Anime(_) => div().into_any_element(),
        }
    }
}

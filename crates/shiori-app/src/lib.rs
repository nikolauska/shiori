//! The app's state and the steps that move data between the crates. The
//! binary's command-line mode and the UI both drive these.

pub mod airing;
pub mod backup;
pub mod detection;
pub mod episode_notices;
pub mod export;
pub mod home;
pub mod i18n;
pub mod import;
pub mod list_view;
pub mod mal_xml;
pub mod palette;
pub mod posters;
pub mod refresh;
pub mod sequels;
pub mod service;
pub mod single_instance;
pub mod startup;
pub mod state;
pub mod stats;
pub mod sync;
pub mod tracking;
pub mod undo;
pub mod update;
pub mod upload;

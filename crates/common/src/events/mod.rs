


mod parser;
mod extension;
mod app;
mod ui;
mod database;

use uuid::Uuid;

pub use app::AppEvent;
pub use extension::ExtensionEvent;
pub use parser::ParserEvent;
pub use ui::UiEvent;
pub use database::DatabaseEvent;

mod domain_main;
mod domain_pane;
mod domain_static;
mod primitives;
mod events;
mod styles;
mod traits;

/// Prelude: Exports components and traits used to compose the UI
pub mod prelude {
	// Re-export of common traits and types used by UI components
	pub use super::traits::Component;
	pub use super::traits::ComponentRender;
	pub use super::traits::ComponentInput;
	// Re-export of common traits and types used by UI components
	pub use super::events::ComponentEvent;
	// Re-export of UI components
	pub use super::domain_static::*;
	pub use super::domain_pane::*;
	pub use super::domain_main::*;
}



/// Re-export of common traits and types used by UI components
mod component_builder {
	pub use super::events::ComponentEvent;
	pub use super::primitives::input_state::*;
	pub use super::traits::*;
	pub use super::styles::*;
	pub use crate::model::ctx;
	pub use crossterm::event::{ KeyCode, KeyEvent };
	pub use ratatui::prelude::{ Alignment, Frame, Modifier, Style, Rect };
	pub use ratatui::widgets::{ Block, Borders };
}



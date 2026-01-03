//! Application Context for TUI rendering.
//!
//! The context provides read-only access to the application state for rendering.
//! Data flows through the Flux pattern:
//! - ColumnarStore lives in StorageActor thread
//! - ExtensionRegistry lives in ExtensionActor thread  
//! - UI state caches what's needed for rendering (extension list, query results, etc.)
//! - To access actor data, emit AppEvent queries

use crate::model::request::UiRequest;
use crate::model::cache::UiCache;
use crate::model::state::UiState;

/// Context passed to views and components during rendering.
///
/// In the Flux architecture, views are pure - they only read from state.
/// They cannot directly access actors (ColumnarStore, ExtensionRegistry).
/// Instead, they read cached data from UiState and emit AppEvents to query actors.
pub struct UiContext<'a> {
	/// UI state containing all data needed for rendering
	pub state: &'a UiState,
	pub cache: &'a UiCache,
	pub request: &'a UiRequest,
}

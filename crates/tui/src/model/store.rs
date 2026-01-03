use crate::model::request::UiRequest;
use super::context::UiContext;
use super::state::UiState;
use super::cache::UiCache;

/// UiStore: the combined container for UI state and cached data.
pub struct UiStore {
	/// Reactive state that drives UI rendering and navigation
	pub state: UiState,
	/// Local cache for data retrieved from other actors
	pub cache: UiCache,
	///
	pub request: UiRequest,
}

impl UiStore {
	/// Creates a new `UiStore` with fresh state and cache.
	pub fn new() -> Self {
		Self {
			state: UiState::new(),
			cache: UiCache::new(),
			request: UiRequest::new(),
		}
	}

	/// Returns a context object that provides read-only access to state and cache.
	pub fn ctx(&self) -> UiContext<'_> {
		UiContext { state: &self.state, cache: &self.cache, request: &self.request }
	}
}
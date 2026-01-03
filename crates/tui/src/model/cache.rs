
use common::types::{DateEntry, ExtensionEntry, TrendEntry};
use common::traits::HasID;

/// Generic cache wrapper to represent the initialization state of data.
pub enum Cache<T> {
	/// Data has not been requested or loaded yet.
	Uninitialized,
	/// Data is successfully loaded and ready for use.
	Ready(T),
	/// Data was requested but found to be empty.
	Empty,
}

impl<T> Cache<Vec<T>> {
	pub fn get_at(&self, index: usize) -> Option<&T> {
		match self {
			Cache::Ready(items) => items.get(index),
			_ => None,
		}
	}

	pub fn insert(&mut self, entry: T) {
		match self {
			Cache::Ready(items) => items.push(entry),
			Cache::Empty | Cache::Uninitialized => *self = Cache::Ready(vec![entry]),
		}
	}
}

impl<T> Cache<Vec<T>>
where
	T: HasID,
{
	pub fn id_at(&self, index: usize) -> Option<T::Id> {
		self.get_at(index).map(|item| item.id())
	}
}


/// UiCache: local cache for the TUI to store data fetched from actors.
///
/// This avoids frequent cross-thread requests for data that doesn't change
/// often, like the list of available trends or extensions.
pub struct UiCache {
	/// Cache of available trends in the loaded database
	pub trends: Cache<Vec<TrendEntry>>,
	/// Cache of available dates in the loaded database
	pub dates: Cache<Vec<DateEntry>>,
	/// Cache of available extensions in the registry
	pub extensions: Cache<Vec<ExtensionEntry>>,
}

impl UiCache {
	/// Creates a new, uninitialized `UiCache`.
	pub fn new() -> Self {
		Self {
			trends: Cache::Uninitialized,
			dates: Cache::Uninitialized,
			extensions: Cache::Uninitialized,
		}
	}
}



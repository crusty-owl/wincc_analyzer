use std::sync::Arc;

use chrono::NaiveDate;
use uuid::Uuid;

use crate::traits::HasID;

/// TrendEntry: name and index of a trend in the time series data.
/// Primary use for the UI, but can also act as a lookup for a specific trend
/// by special analytic functions.
#[derive(Debug, Clone)]
pub struct TrendEntry {
	pub name: Arc<str>,
	pub index: usize,
}

impl TrendEntry {
	pub fn new(name: Arc<str>, index: usize) -> Self {
		Self { name, index }
	}
}

impl HasID for TrendEntry {
	type Id = usize;
	fn id(&self) -> Self::Id { self.index }
}

/// DateEntry: represents a date in the system.
///
/// Contains both the raw date value (days since epoch) and a `NaiveDate`
/// for display and manipulation.
#[derive(Debug, Clone)]
pub struct DateEntry {
	/// Days since epoch
	pub date: i32,
	/// Human-readable date representation
	pub display: NaiveDate,
}

impl DateEntry {
	/// Create a new DateEntry from a date (days since epoch).
	/// Returns `None` if the date is invalid.
	pub fn new(date: i32) -> Option<Self> {
		if let Some(display) = NaiveDate::from_epoch_days(date){
			Some( Self { date, display })
		} else {
			None
		}
	}
}

impl HasID for DateEntry {
	type Id = i32;
	fn id(&self) -> Self::Id { self.date }
}

/// ExtensionEntry: information about a loaded extension.
#[derive(Debug, Clone)]
pub struct ExtensionEntry {
	/// Human-readable name of the extension
	pub name: Arc<str>,
	/// Unique identifier for the extension
	pub id: Uuid,
}

impl HasID for ExtensionEntry {
	type Id = Uuid;
	fn id(&self) -> Self::Id { self.id }
}
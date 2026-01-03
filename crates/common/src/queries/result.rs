use uuid::Uuid;

use crate::events::AppEvent;
use crate::queries::IntoResultEvent;

/// QueryResult: container for results returned by various query handlers.
#[derive(Debug, Clone, PartialEq)]
pub enum QueryResult {
	/// Indicates an error occurred during query processing.
	Error,

	/// Result for a trend lookup or selection.
	Trend(u32),
	Date(i32),
	Float(f64),
	Time(i64),
}

impl IntoResultEvent for QueryResult {
	fn into_result(self, id: Uuid, sender: Uuid) -> AppEvent {
		AppEvent::Result{id, sender, query: self}
	}
}

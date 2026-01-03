use uuid::Uuid;

use crate::events::{ExtensionEvent, ParserEvent, UiEvent};
use crate::events::database::DatabaseEvent;
use crate::queries::{Query, QueryResult };

/// AppEvent: The top-level event type for the entire application.
///
/// This enum acts as a container for all specific event types and is used
/// by the dispatcher to route messages between different actors and components.
#[derive(Debug, Clone)]
pub enum AppEvent {
	/// Signals the application to shut down.
	Quit,
	/// Events originating from or directed to the parser.
	Parser(ParserEvent),
	/// Events related to extension management and execution.
	Extension(ExtensionEvent),
	///
	Ui(UiEvent),
	///
	Database(DatabaseEvent),
	/// Query requests (e.g., from UI or Extensions).
	Query(Query),
	/// Response to a previously sent Query.
	Result {
		/// Original request ID
		id: Uuid,
		/// ID of the component that handled the query
		sender: Uuid,
		/// The result of the query
		query: QueryResult
	},
}


impl From<ParserEvent> for AppEvent {
	fn from(event: ParserEvent) -> Self {
		Self::Parser(event)
	}
}

impl From<ExtensionEvent> for AppEvent {
	fn from(event: ExtensionEvent) -> Self {
		Self::Extension(event)
	}
}

impl From<UiEvent> for AppEvent {
	fn from(event: UiEvent) -> Self {
		Self::Ui(event)
	}
}

impl From<Query> for AppEvent {
	fn from(event: Query) -> Self {
		Self::Query(event)
	}
}

impl From<DatabaseEvent> for AppEvent {
	fn from(event: DatabaseEvent) -> Self {
		Self::Database(event)
	}
}

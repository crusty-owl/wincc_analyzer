//! UI reducer implementation.
//!
//! This module contains the [`UiReducer`], which is responsible for
//! transforming [`UiStore`] state in response to high-level [`AppEvent`]s.
//!
//! ## Role in the architecture
//!
//! - Acts as the **UI domain reducer**
//! - Receives already-normalized domain events (`Parser`, `Extension`, `Database`, `Ui`)
//! - Mutates **only UI-owned state and caches**
//! - Never performs side effects (I/O, async work, queries)
//!
//! Actors handle all side effects; this reducer only updates
//! the UI projection of the application state.

use uuid::Uuid;

use common::events::{AppEvent, DatabaseEvent, ExtensionEvent, ParserEvent, UiEvent};
use common::queries::{QueryResult, UiQuery};
use common::traits::Reducer;
use common::types::ExtensionEntry;
use crate::model::{ResultData, ResultState};
use super::store::UiStore;

use crate::router::{AppRoute, InputRoute, PaneFocus};

/// UI reducer responsible for handling all UI-related state transitions.
///
/// This reducer:
/// - Owns navigation (`AppRoute`, `InputRoute`)
/// - Tracks active work (`work_id`)
/// - Updates UI caches (extensions, trends, results)
/// - Reacts to parser, extension, database, and UI events
///
/// It does **not** trigger side effects or dispatch events.
pub struct UiReducer;

impl Reducer<UiStore> for UiReducer {
	/// Entry point for state reduction.
	///
	/// Routes incoming [`AppEvent`]s to more focused handler functions.
	fn reduce(&self, store: &mut UiStore, event: &AppEvent) {
		match event {
			AppEvent::Parser(event) => handle_parser_event(store, event),
			AppEvent::Extension(event) => handle_extension_event(store, event),
			AppEvent::Ui(event) => handle_ui_event(store, event),
			AppEvent::Database(event) => handle_database_event(store, event),
			AppEvent::Result { id, sender, query } => handle_result_event(store, *id, *sender, query),
			_ => {}
		}
	}
}

/// Handles parser lifecycle events and updates UI loading state.
///
/// Parser events drive:
/// - File loading progress
/// - Route transitions (`FileSelect → Loading → Analysis`)
/// - Error reporting
fn handle_parser_event(store: &mut UiStore, event: &ParserEvent) {
	match event {
		ParserEvent::StartRequest { id, path: _ } => {
			// Track active work if no other task is running
			store.state.assign_work_id(id)
		}

		ParserEvent::ProgressUpdate { id, progress } => {
			// Only react if this event belongs to the active work
			if store.state.work_id == Some(*id) {
				// Transition to loading screen if needed
				match store.state.main_route {
					AppRoute::FileSelect => store.state.main_route = AppRoute::Loading,
					_ => {}
				}
				// Update progress bar value
				store.state.progress = Some(*progress);
			}
		}

		ParserEvent::Error { id, error } => {
			if store.state.work_id == Some(*id) {
				// Return to file selection on error
				store.state.main_route = AppRoute::FileSelect;

				// Display user-facing error message
				store.state.ui_message = Some(*error);

				// Clear active work
				store.state.reset_work_id()
			}
		}

		ParserEvent::Complete { id } => {
			if store.state.work_id == Some(*id) {
				// Successful parse transitions to analysis view
				store.state.main_route = AppRoute::Analysis;

				// Clear active work
				store.state.work_id = None;
			}
		}
		_ => {}
	}
}

/// Handles extension execution and result events.
///
/// Responsible for:
/// - Tracking extension execution lifecycle
/// - Updating result cache
/// - Resetting input flow after execution
fn handle_extension_event(store: &mut UiStore, event: &ExtensionEvent) {
	match event {
		ExtensionEvent::Execute { id, extension_id: _ } => {
			store.state.assign_work_id(id)
		}

		ExtensionEvent::Result { id, column_labels, row_labels, data } => {
			if store.state.work_id == Some(*id) {
				// Store result in state
				store.state.result = ResultState::Ready(ResultData::new(column_labels, row_labels, data));
				// reset the input route
				store.state.input_route = InputRoute::ExtensionList;
				// reset work id
				store.state.reset_work_id()
			}
		}

		ExtensionEvent::Error { id, error } => {
			if store.state.work_id == Some(*id) {
				// set the result state to error
				store.state.result = ResultState::Error(*error);
				// reset the input route
				store.state.input_route = InputRoute::ExtensionList;
				// reset work id
				store.state.reset_work_id()
			}
		}

		ExtensionEvent::ExtensionRegistered { id: _, extension_id, extension_name } => {
			let entry = ExtensionEntry { id: *extension_id, name: extension_name.clone() };
			store.cache.extensions.insert(entry);
		}

		_ => {} // Ignore other events for now
	}
}

/// Handles UI-originated events.
///
/// These events represent **user intent**, not domain activity.
fn handle_ui_event(store: &mut UiStore, event: &UiEvent) {
	match event {

		UiEvent::SwitchFocus => {
			store.state.pane_focus = match store.state.pane_focus {
				PaneFocus::Input => PaneFocus::Result,
				PaneFocus::Result => PaneFocus::Input,
			}
		}

		UiEvent::AddQueryToStore { id, sender, query } => {
			// add the request to the query store
			store.request.add_request(*id, *sender, query.clone());

			// update the input route based on the query type
			store.state.input_route = match query {
				UiQuery::GetTrend =>  InputRoute::TrendList,
				UiQuery::GetDate => InputRoute::DateList,
				UiQuery::GetFloat(_) | UiQuery::GetTime(_) => InputRoute::ArgumentInput,
			};
		}
		_ => {}
	}
}

/// Handles database-originated events.
///
/// These events update UI caches but do not affect navigation.
fn handle_database_event(store: &mut UiStore, event: &DatabaseEvent) {
	match event {
		DatabaseEvent::TrendHeadersStored(headers) => {
			for entry in headers {
				store.cache.trends.insert(entry.clone());
			}
		}
		_ => {}
	}
}

/// Handles query results returned to the UI.
///
/// Currently only clears request bookkeeping.
/// Future implementations may update UI caches or trigger navigation.
fn handle_result_event(store: &mut UiStore, id: Uuid, sender: Uuid, event: &QueryResult) {
	// Check if the store request contains the sender and id
	if store.request.contains_request(id, sender) {
		// Reset store request
		store.request.remove_request();
	}

	match event {
		_ => {} // Ignore other events for now
	}

}

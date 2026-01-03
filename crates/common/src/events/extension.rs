use std::sync::Arc;
use uuid::Uuid;
use crate::message::UiMessage;
use crate::queries::Query;
use crate::types::{Matrix, ResultCell};

/// ExtensionEvent: Events specific to the extension system.
#[derive(Debug, Clone)]
pub enum ExtensionEvent {
    /// Request to execute a specific extension.
    Execute {
		/// Request ID
		id: Uuid,
		/// ID of the extension to run
		extension_id: Uuid,
	},

	/// Response containing the result of an extension execution.
	Result {
		/// Original request ID
		id: Uuid,
		/// column labels
		column_labels: Vec<String>,
		/// row labels
		row_labels: Vec<String>,
		/// matrix data
		data: Matrix<ResultCell>,
	},

	/// Signals that an error occurred during extension execution.
	Error {
		/// Original request ID
		id: Uuid,
		/// Error details
		error: UiMessage,
	},
	
	/// Broadcasted when a new extension is successfully registered.
	ExtensionRegistered {
		/// Internal ID for the registered instance
		id: Uuid,
		/// ID of the extension
		extension_id: Uuid,
		/// Friendly name of the extension
		extension_name: Arc<str>,
	},
}
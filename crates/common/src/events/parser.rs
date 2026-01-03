use uuid::Uuid;
use crate::message::UiMessage;
use crate::types::DataPoint;

/// ParserEvent: Events related to the CSV parsing process.
#[derive(Debug, Clone, PartialEq)]
pub enum ParserEvent {
	/// Start parsing a file at the given path.
	StartRequest {
		/// Request ID
		id: Uuid,
		/// Path to the CSV file
		path: std::path::PathBuf,
	},
	
	/// Update on the parsing progress.
	ProgressUpdate {
		/// Original request ID
		id: Uuid,
		/// Progress percentage (0.0 to 1.0)
		progress: f64,
	},
	
	/// Batch of column headers discovered in the file.
	HeaderBatch {
		/// Original request ID
		id: Uuid,
		/// List of trend names
		headers: Vec<String>,
	},
	
	/// Batch of parsed data points.
	DataPointBatch {
		/// Original request ID
		id: Uuid,
		/// List of data points
		data_points: Vec<DataPoint>,
	},
	
	/// Error encountered during parsing.
	Error {
		/// Original request ID
		id: Uuid,
		/// Error details
		error: UiMessage,
	},
	
	/// Parsing completed successfully.
	Complete {
		/// Original request ID
		id: Uuid,
	},
}
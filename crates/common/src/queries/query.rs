use uuid::Uuid;

use crate::queries::{ DatabaseQuery, UiQuery };

/// Query: generic wrapper for different types of queries in the system.
///
/// Used to request information across actor boundaries.
#[derive(Debug, Clone, PartialEq)]
pub enum Query {
	/// A query directed to the database.
	Database {
		/// Unique ID for this request
		id: Uuid,
		/// ID of the component requesting the information
		sender: Uuid,
		/// The actual database query
		query: DatabaseQuery,
	},

	/// A query directed to the UI.
	Ui {
		/// Unique ID for this request
		id: Uuid,
		/// ID of the component requesting the information
		sender: Uuid,
		/// The actual UI query
		query: UiQuery,
	},
}

impl Query {
	pub fn id(&self) -> Uuid {
		match self {
			Query::Database { id, .. } => *id,
			Query::Ui { id, .. } => *id,
		}
	}
	
	
}
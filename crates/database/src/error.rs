use thiserror::Error;

/// Errors that can occur during database operations.
#[derive(Error, Debug)]
pub enum DatabaseError {
	/// Requested trend index or name was not found in the database.
	#[error("Trend not found")]
	TrendNotFound,
}
use thiserror::Error;

#[derive(Error, Debug)]
pub enum TuiError {
	#[error("IO error: {0}")]
	Io(#[from] std::io::Error),

	#[error("FFailed to abort task in 100 milliseconds for unknown reason")]
	AbortTask,
}


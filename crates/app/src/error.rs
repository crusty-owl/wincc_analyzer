use thiserror::Error;


/// Top-level error type for the application.
///
/// Wraps errors from all subsystems (TUI, Storage, Parser, Extensions)
/// to provide a unified error handling mechanism in `main`.
#[derive(Error, Debug)]
pub enum AppError {
	/// Error originating from the TUI subsystem.
	#[error("TUI error")]
	Tui(#[from] tui::error::TuiError),

	/// Error originating from the storage/database subsystem.
	#[error("Storage error")]
	Storage(#[from] database::error::DatabaseError),

	/// Error originating from the CSV parser subsystem.
	#[error("Parser error")]
	Parser(#[from] parser::error::ParserError),

	/// Error originating from the extension engine.
	#[error("Extension error")]
	Extension(#[from] extension::engine::ExtensionError),

	/// Standard IO error.
	#[error("IO error")]
	Io(#[from] std::io::Error),

	/// Error indicating that the application is not running in a TTY.
	#[error("Terminal is not a TTY")]
	NotATty,

	/// Signal that an application shutdown was requested.
	#[error("Application shutdown requested")]
	Shutdown,
}

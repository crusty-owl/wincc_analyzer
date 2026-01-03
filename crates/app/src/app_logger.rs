use std::fs::{ self, File };

/// AppLogger: initializes the application's logging system.
///
/// It sets up a tracing subscriber that writes logs to a file named `app.log`
/// in the current working directory.
pub struct AppLogger;

impl AppLogger {
	/// Creates and initializes the logger.
	///
	/// # Panics
	/// Panics if the `app.log` file cannot be created.
	pub fn new() -> Self {

		// Create the `logs` directory if it doesn't exist
		fs::create_dir_all("logs")
			.expect("Failed to create logs directory");

		// Initialize logging to a file
		let log_file = File::create("logs/app.log")
			.expect("Failed to create log file");
		tracing_subscriber::fmt()
			.with_writer(log_file)
			.with_ansi(false)
			.init();

		Self
	}
}
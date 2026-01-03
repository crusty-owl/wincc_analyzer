
/// Message: standard error messages used across the application.
#[derive(Debug, Copy, Clone, PartialEq)]
pub enum UiMessage {
	/// File was not found at the specified path.
	FileNotFound,
	/// Error occurred during text encoding or decoding.
	EncodingError,
	///
	FormatErrorFloat,
	///
	FormatErrorTime,
	///
	MissingArgument,
}

impl UiMessage {
	/// Returns the string representation of the message.
	pub fn as_str(&self) -> &'static str {
		match self {
			UiMessage::FileNotFound => "File not found",
			UiMessage::EncodingError => "Encoding error",
			UiMessage::FormatErrorFloat => "Format error: Could not parse float",
			UiMessage::FormatErrorTime => "Format error: Could not parse time",
			UiMessage::MissingArgument => "Missing argument",
		}
	}
	
}

/// Trait for types that can be converted into a `Message`.
pub trait ToMessage {
	fn to_msg(&self) -> UiMessage;
}
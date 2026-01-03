use thiserror::Error;
use uuid::Uuid;
use common::message::{UiMessage, ToMessage};

use crate::host_bindings::extension::RunError;

/// Errors that can occur within the extension system.
#[derive(Error, Debug)]
pub enum ExtensionError {
	/// Failed to load an extension from disk or bytes.
	#[error("Failed to load extension: {0}")]
	LoadExtension(String),

	/// A requested extension was not found in the registry.
	#[error("Extension not found: {0}")]
	NotFound(String),

	/// Attempted to register an extension that is already present.
	#[error("Extension already registered: {0}")]
	AlreadyRegistered(String),

	/// An error occurred during the execution of an extension.
	#[error("Extension execution failed: {0}")]
	ExecutionError(String),

	/// Errors originating from the Wasmtime runtime.
	#[error("WASM runtime error: {0}")]
	WasmError(#[from] wasmtime::Error),

	///
	#[error("Execution error: {0}")]
	Execution(#[from] RunError),
	
	/// Standard IO errors.
	#[error("IO error: {0}")]
	IoError(#[from] std::io::Error),
	
	/// General runtime or initialization errors.
	#[error("Runtime error: {0}")]
	RuntimeError(String),

	/// Specific extension ID was not found.
	#[error("Extension not found: {0}")]
	ExtensionNotFound(Uuid),
	
	/// Catch-all for other error types.
	#[error("Other error: {0}")]
	Other(String),

	/// Error when sending an event through a channel.
	#[error("Send error")]
	SendError,

	#[error("Linker error: {0}")]
	LinkerError(String),
}

impl ToMessage for ExtensionError {
	/// Converts the error into a user-facing `Message`.
	fn to_msg(&self) -> UiMessage {
		match self {
			_ => UiMessage::FileNotFound
		}
	}
}
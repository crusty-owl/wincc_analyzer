pub mod wit;


pub mod extension{
	pub use super::wit::Extension;
	pub use super::wit::ExtensionState;
	pub use super::wit::latest::{ExtensionResult, RunError};
	pub use super::wit::configure_linker;
}
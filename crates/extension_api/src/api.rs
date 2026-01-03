//! Extension API for building WinCC Analyzer extensions.
//!
//! This crate provides the types and macros needed to create extensions
//! that can be loaded by the WinCC Analyser host application.
//!
//! # Example
//!
//! ```rust,ignore
//! use extension_api::prelude::*;
//!
//! struct MyExtension;
//!
//! impl Extension for MyExtension {
//!     fn metadata() -> ExtensionMetadata {
//!         ExtensionMetadata {
//!             id: "com.example.my-extension".into(),
//!             name: "My Extension".into(),
//!             description: "Does cool things".into(),
//!             arguments: vec![],
//!             api_version: API_VERSION,
//!         }
//!     }
//!
//!     fn run() -> Result<String, String> {
//!         Ok("Success!".into())
//!     }
//! }
//!
//! extension_api::register_extension!(MyExtension);
//! ```

mod wit;

pub use wit::wincc_analyzer::extension::queries::*;
pub use wit::wincc_analyzer::extension::types::*;
pub trait Extension: Send + Sync {
	fn new() -> Self where Self: Sized;
	fn run(&mut self) -> Result<ExtensionResult, RunError>;
}

#[macro_export]
macro_rules! register_extension {
    ($extension_type:ty) => {
        #[unsafe(export_name = "init-extension")]
        pub extern "C" fn __init_extension() {
            $crate::register_extension(|| {
                Box::new(<$extension_type as $crate::Extension>::new())
            });
        }
    };
}

#[doc(hidden)]
pub fn register_extension(build_extension: fn() -> Box<dyn Extension>) {
	unsafe { EXTENSION = Some((build_extension)()) }
}

fn extension() -> &'static mut dyn Extension {
	#[expect(static_mut_refs)]
	unsafe { EXTENSION.as_deref_mut().unwrap() }
}

static mut EXTENSION: Option<Box<dyn Extension>> = None;
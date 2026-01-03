//!

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use tokio::sync::RwLock;
use tokio::fs::read;
use tokio::sync::mpsc::UnboundedSender;
use wasmtime::Engine;
use wasmtime::{Config, Linker};
use wasmtime::component::Component;
use uuid::Uuid;
use common::events::{AppEvent, ExtensionEvent};
use crate::error::ExtensionError;
use crate::host_bindings::extension::{Extension, ExtensionState};

/// ExtensionRegistry: manages the lifecycle and storage of WASM extension components.
///
/// It provides a central location for loading, storing, and retrieving
/// compiled WASM components that can be executed as extensions.
pub struct ExtensionRegistry {
	/// Shared Wasmtime engine
	engine: Engine,
	/// Thread-safe map of extension IDs to their compiled instances
	extensions: RwLock<HashMap<Uuid, Arc<ExtensionInstance>>>,
}

impl ExtensionRegistry {
	/// Create a new extension registry with default configuration.
	pub fn new() -> Result<Self, ExtensionError> {
		// Set up configuration for the WASM engine
		let mut config = Config::new();
		config.async_support(true);
		config.wasm_component_model(true);

		// Set up engine and linker
		let engine = Engine::new(&config)?;

		// Create empty extension map
		let extensions = RwLock::new(HashMap::new());

		// Return self
		Ok(Self { engine, extensions })
	}

	/// Retrieves a compiled extension instance by its ID.
	pub async fn get(&self, id: Uuid) -> Result<Arc<ExtensionInstance>, ExtensionError> {
		let extensions = self.extensions.read().await;
		match extensions.get(&id) {
			Some(component) => Ok(component.clone()),
			None => Err(ExtensionError::ExtensionNotFound(id)),
		}
	}

	pub async fn register_extension(&mut self, name: &str, wasm_bytes: &[u8] ) -> Result<(), ExtensionError> {

		let instance = self.load_from_bytes(Arc::from(name), wasm_bytes).await?;
		let mut extensions = self.extensions.write().await;
		extensions.insert(instance.id, Arc::new(instance));

		Ok(())
	}

	pub async fn iter_extensions(&self)-> impl Iterator<Item = (Uuid, Arc<str>)> {
		// Get read access to the map
		let extensions = self.extensions.read().await;
		// create the return iterator
		extensions
			.iter()
			.map(|(id, ext)| (*id, ext.name.clone()))
			.collect::<Vec<_>>() // release lock
			.into_iter()
	}

	/// Returns a reference to the underlying Wasmtime engine.
	pub fn engine(&self) -> &Engine {
		&self.engine
	}

	/// Loads an extension from raw WASM bytes.
	async fn load_from_bytes(&self, name: Arc<str>, wasm_bytes: &[u8]) -> Result<ExtensionInstance, ExtensionError> {
		// Compile the WASM bytes into a component
		let component = Component::new(&self.engine, wasm_bytes)?;

		Ok(ExtensionInstance {
			name,
			id: Uuid::now_v7(),
			component,
			initialized: AtomicBool::new(false),
		})

	}
}

/// ExtensionInstance: represents a compiled and ready-to-run WASM extension.
pub struct ExtensionInstance {
	/// Name of the extension
	name: Arc<str>,
	/// Unique identifier for this instance
	id: Uuid,
	/// The compiled WASM component
	component: Component,
	/// initialized tracker
	initialized: AtomicBool,
}

impl ExtensionInstance {
	/// Returns the unique ID of this extension instance.
	pub fn id(&self) -> Uuid {
		self.id
	}
	
	/// Returns a reference to the compiled WASM component.
	pub fn component(&self) -> &Component {
		&self.component
	}

	/// Checks if this extension has been initialized
	pub fn is_initialized(&self) -> bool {
		self.initialized.load(Ordering::Acquire)
	}

	/// Marks this extension as initialized
	pub fn mark_initialized(&self) {
		self.initialized.store(true, Ordering::Release);
	}
}
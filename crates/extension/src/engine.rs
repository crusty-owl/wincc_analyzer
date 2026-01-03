
use std::collections::HashMap;
use std::sync::Arc;

use tokio::sync::mpsc::{ self, UnboundedSender };
use tokio::sync::RwLock;
use tracing::info;
use uuid::Uuid;
use wasmtime::component::{ Linker, ResourceTable};
use wasmtime::{ Store };
use wasmtime_wasi::WasiCtx;

use common::queries::{Query, QueryResult };
use common::types::{Matrix, ResultCell};
use crate::registry::{ExtensionRegistry, ExtensionInstance};
pub use crate::error::ExtensionError;
use crate::host_bindings::extension::{Extension, ExtensionState, ExtensionResult, configure_linker };

/// ExtensionEngine: orchestrates the execution of WASM extensions.
///
/// It manages the WASM environment, including the linker, host bindings,
/// and communication channels between the host and the extensions.
pub struct ExtensionEngine {
	/// Wasmtime linker for component model
	linker: Linker<ExtensionState>,
	/// Sender to dispatch queries from extensions back to the system
	tx: UnboundedSender<Query>,
	/// Map of active extension instance IDs to their respective query response channels
	channels: Arc<RwLock<HashMap<Uuid, UnboundedSender<QueryResult>>>>
}

impl ExtensionEngine {
	/// Creates a new ExtensionEngine.
	///
	/// # Arguments
	/// * `registry` - The extension registry providing the WASM engine
	/// * `tx` - Sender for queries originating from extensions
	pub fn new(registry: &ExtensionRegistry, tx: UnboundedSender<Query>) -> Result<Self, ExtensionError> {
		// Configure linker with engine from extension registry
		let mut linker = Linker::<ExtensionState>::new(&registry.engine());
		wasmtime_wasi::p2::add_to_linker_async(&mut linker)?;

		configure_linker(&mut linker)?;

		let channels = Arc::new(RwLock::new(HashMap::new()));
		
		Ok(Self { linker, tx, channels })
	}

	/// Runs an extension identified by its ID.
	pub async fn run(&self, registry: &ExtensionRegistry, id: Uuid) -> Result<ExtensionResult, ExtensionError> {
		// Get extension instance from registry
		let extension = registry.get(id).await?;

		// Run extension instance
		self.run_loaded(registry, extension).await
	}

	/// Internal method to run a pre-loaded extension instance.
	async fn run_loaded(&self, registry: &ExtensionRegistry, instance: Arc<ExtensionInstance>) -> Result<ExtensionResult, ExtensionError> {
		// Create channels for host <-> extension communication
		let (response_tx, response_rx) = mpsc::unbounded_channel();
		info!("channel created");
		// Get the id of the extension instance
		let instance_id = instance.id();

		// Store the channel in the engine's channel map so we can route responses back
		{
			let mut channels = self.channels.write().await;
			channels.insert(instance_id, response_tx);
		}

		info!("channel stored");

		// Create an extension state with channels and id
		// This state is accessible from the extension's host imports
		let state = ExtensionState {
			id: instance_id,
			request: self.tx.clone(),
			response: response_rx,
			ctx: WasiCtx::default(),
			table: ResourceTable::new(),
		};


		info!("state created");
		// create an extension store
		let mut store = Store::new(registry.engine(), state);


		info!("store created, try create instance");
		// Instantiate the extension
		let extension = Extension::instantiate(&mut store, instance.component(), &self.linker).await?;

		// let extension = V0_1_0::instantiate_async(&mut store, instance.component(), &self.linker).await;

		// let extension = match extension {
		// 	Ok(extension) => extension,
		// 	Err(e) => {
		// 		info!("failed to instantiate extension: {}", e);
		// 		return Err(ExtensionError::LoadExtension(e.to_string()))
		// 	}
		// };

		if !instance.is_initialized() {
			extension.initialize(&mut store).await?;
			instance.mark_initialized();
		}
		
		info!("instance created, try run");
		// Run the extension's entry point
		let result = extension.run(&mut store).await;

		
		// Cleanup: remove the channel once the extension finishes execution
		{
			let mut channels = self.channels.write().await;
			channels.remove(&instance_id);
		}

		match result {
			Ok(result) => {
				info!("instance run, result: {:?}", result);
				Ok(result)

			},
			Err(e) => {
				info!("failed to run extension{}", e);
				Err(e)
			}
		}
	}
	
	/// Retrieves the response channel for a specific sender (extension instance).
	pub async fn get_channel(&self, sender: Uuid) -> Option<UnboundedSender<QueryResult>> {
		self.channels.read().await.get(&sender).cloned()
	}
}
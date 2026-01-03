//! Extension Runtime - runs WASM extensions in a dedicated async thread.
//!
//! The extension runtime is an actor that hosts and executes WASM extensions.
//! The extension actor is special because wasmtime operations are async.
//! It runs its own tokio runtime in a dedicated thread, allowing
//! async extension execution without blocking the main thread.

use std::thread::{ self, JoinHandle };
use std::sync::Arc;

use tokio::runtime::Runtime;
use tokio::sync::mpsc::{ self, UnboundedSender, UnboundedReceiver };
use tracing::{error, info};
use uuid::Uuid;

use common::channel::ChannelHandle;
use common::events::{AppEvent, ExtensionEvent};
use common::message::ToMessage;
use common::traits::Actor;

use crate::engine::ExtensionEngine;
use crate::error::ExtensionError;
use crate::registry::ExtensionRegistry;
use crate::bundle::load_bundled_extensions;

/// Extension runtime that executes WASM extensions asynchronously.
///
/// # Thread Model
/// - Owns a dedicated OS thread with its own tokio runtime
/// - Async operations (wasmtime) run on this thread's runtime
/// - Uses unbounded channels for cross-thread communication
pub struct ExtensionRuntime {
	/// Handle to the worker thread
	thread_handle: Option<JoinHandle<()>>,
	/// Sender for the dispatcher to send events to this actor
	actor_tx: UnboundedSender<AppEvent>,

}

impl ExtensionRuntime {
	/// Creates and starts a new extension runtime.
	///
	/// # Arguments
	/// * `dispatcher_tx` - Sender to communicate results back to the dispatcher
	///
	/// # Errors
	/// Returns an error if the actor fails to initialize (e.g., runtime creation fails).
	pub fn new(dispatcher_tx: UnboundedSender<AppEvent>) -> Result<Self, ExtensionError> {
		// Channel for dispatcher -> actor communication
		let (actor_tx, actor_rx) = mpsc::unbounded_channel();

		// Spawn a thread with its own async runtime
		let thread_handle = thread::Builder::new()
			.name("extension-runtime".into())
			.spawn(move || {
				// Create a new tokio runtime for this thread
				// This allows us to run async wasmtime operations
				let rt = Runtime::new().expect("Failed to create extension runtime");

				// Run the async main loop on this runtime
				if let Err(e) = rt.block_on(Self::async_main( actor_rx, dispatcher_tx )) {
					error!("Extension actor async loop failed: {}", e);
					return;
				}

				info!("Extension actor runtime shutting down");
			})
			.map_err(|e| ExtensionError::RuntimeError(e.to_string()))?;

		info!("Extension actor created");

		Ok(Self {
			thread_handle: Some(thread_handle),
			actor_tx,
		})
	}

	/// Async main loop - processes events using async wasmtime operations.
	///
	/// This runs on the extension thread's dedicated tokio runtime,
	/// allowing full use of async/await for WASM execution.
	async fn async_main(mut rx: UnboundedReceiver<AppEvent>, tx: UnboundedSender<AppEvent>) -> Result<(), ExtensionError> {
		info!("Extension actor async loop started");
		// Create a channel for queries from extensions
		let mut query = ChannelHandle::new();

		// Create a mutable registry
		let mut registry = ExtensionRegistry::new()?;

		// Load bundled extensions
		load_bundled_extensions(&mut registry).await?;

		// Load external extensions
		// TODO implement loading of external extensions

		// Broadcast registration of all extensions
		Self::broadcast_registration(&registry, tx.clone()).await?;

		// Store the initialized registry and engine in Arc.
		let registry = Arc::new(registry);
		// Create the engine that executes extensions
		let engine = Arc::new(ExtensionEngine::new(&registry, query.sender())?);


		// Main event loop
		loop {
			tokio::select! {
				// Handle extension events from a dispatcher
				Some(event) = rx.recv() => {
					match event {
						// Execute extension asynchronously
						AppEvent::Extension(ext_event) => match ext_event {
							ExtensionEvent::Execute { id, extension_id } => {
								info!("Executing extension {:?} for request {:?}", extension_id, id);

								// clone registry
								let registry = registry.clone();
								let engine = engine.clone();
								let tx = tx.clone();

								tokio::spawn(async move {
									info!("Task started for extension {:?}", extension_id);
									// execute extension
									let result = engine.run(&registry, extension_id).await;

									// Send the result or error back to the dispatcher
									let response = match result {
										Ok(r ) => AppEvent::from(r.into_result(id)),
										Err(e) => AppEvent::from(ExtensionEvent::Error { id, error: e.to_msg() }),
									};

									let _ = tx.send(response);
								});
							}
							_ => {}
						}

						// Quit signal
						AppEvent::Quit => {
							info!("Extension actor received Quit signal");
							break;
						}

						AppEvent::Result{id: _, sender, query} => {
							info!("Runtime received result {:?}", query);
							if let Some(response) = engine.get_channel(sender).await {
								info!("Sending query to extension: {:?}", query);
								let _ = response.send(query);
							}
						}

						// Ignore events we don't care about
						_ => {}
					}
				}
				// Handle queries from extensions
				Some(query) = query.next() => {
					info!("Received query from extension: {:?}", query);
					let event = AppEvent::from(query.clone());

					let _ = tx.send(event);
					}
				}
			}

		info!("Extension actor async loop stopped");
		Ok(())
	}

	async fn broadcast_registration(registry: &ExtensionRegistry, tx: UnboundedSender<AppEvent>) -> Result<(), ExtensionError> {
		for (extension_id, name) in registry.iter_extensions().await {
			info!("Broadcasting extension registration: {:?} ({:?})", extension_id, name);

			let event = AppEvent::from(
				ExtensionEvent::ExtensionRegistered {
					id: Uuid::new_v4(),           // unique event id
					extension_id,                 // stable extension id
					extension_name: name,
				},
			);

			tx.send(event)
				.map_err(|_| ExtensionError::SendError)?;
		}

		Ok(())
	}
}


impl Actor for ExtensionRuntime {
	fn sender(&self) -> UnboundedSender<AppEvent> {
		self.actor_tx.clone()
	}

	fn shutdown(&mut self) {
		// Send quit signal
		let _ = self.actor_tx.send(AppEvent::Quit);

		// Wait for the thread (and its runtime) to finish
		if let Some(handle) = self.thread_handle.take() {
			info!("Waiting for extension actor thread to finish");
			if let Err(e) = handle.join() {
				error!("Extension actor thread panicked: {:?}", e);
			}
		}
	}
}

impl Drop for ExtensionRuntime {
	fn drop(&mut self) {
		self.shutdown();
	}
}



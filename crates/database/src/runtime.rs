

use std::thread::{ self, JoinHandle };

use tokio::sync::mpsc::{ self, UnboundedSender, UnboundedReceiver };
use uuid::Uuid;
use tracing::{info, error, debug, warn};

use common::events::{ AppEvent, ParserEvent, DatabaseEvent };
use common::queries::prelude::*;
use common::traits::Actor;
use common::types::DataPoint;

use crate::engine::DatabaseEngine;
use crate::error::DatabaseError;
use crate::traits::Queryable;

/// DatabaseRuntime: actor that manages the storage engine in a dedicated thread.
///
/// It handles data ingestion from the parser and processes queries from
/// other parts of the system without blocking the main execution thread.
pub struct DatabaseRuntime {
	/// Handle to the worker thread - Some while running, None after shutdown
	thread_handle: Option<JoinHandle<()>>,
	/// Sender for the dispatcher to send events to this actor
	actor_tx: UnboundedSender<AppEvent>,

}

impl DatabaseRuntime {
	/// Creates and starts a new storage actor.
	///
	/// # Arguments
	/// * `dispatcher_tx` - Sender to communicate results back to the dispatcher
	///
	/// # Panics
	/// Panics if the thread fails to spawn.
	pub fn new(dispatcher_tx: UnboundedSender<AppEvent>) -> Self {
		// Channel for dispatcher -> actor communication
		let (actor_tx, actor_rx) = mpsc::unbounded_channel();

		// Spawn the worker thread
		let thread_handle = thread::Builder::new()
			.name("storage-actor".into())
			.spawn(move || {
				Self::thread_main(actor_rx, dispatcher_tx);
			})
			.expect("Failed to spawn storage actor thread");

		info!("Storage actor created");

		Self {
			thread_handle: Some(thread_handle),
			actor_tx,
		}
	}

	/// Main entry point for the worker thread.
	///
	/// Runs a blocking loop that processes events until the channel closes or
	/// a Quit signal is received.
	fn thread_main(
		mut rx: UnboundedReceiver<AppEvent>,
		tx: UnboundedSender<AppEvent>,
	) {
		info!("Storage actor thread started");

		// Create the Engine instance for this thread
		let mut engine = DatabaseEngine::new();

		// Blocking receive loop - this thread is dedicated to storage ops
		while let Some(event) = rx.blocking_recv() {
			match event {
				// Events from the parser for data ingestion
				AppEvent::Parser(event) => { match event {
					ParserEvent::HeaderBatch { id: _, headers} => {
						engine.register_trends(headers);
						
						
						let event = DatabaseEvent::TrendHeadersStored(engine.get_headers());
						if let Err(e) = tx.send(AppEvent::Database(event)) {
							warn!("Failed to send trend headers to dispatcher: {:?}", e);
						}
					},
					ParserEvent::DataPointBatch { id: _, data_points } => engine.insert_batch(data_points),
					ParserEvent::Complete { id: _ } => engine.finalize(),
					_ => {} // Ignore other events
				}}

				// Query events from UI or Extensions
				AppEvent::Query(query) => { match query {
					Query::Database { id, sender, query } => {
						// Execute the query and send the result back to the dispatcher
						let result = DatabaseRuntime::handle_query(&mut engine, id, sender, &query);

						// Send the result back to the dispatcher
						if let Err(e) = tx.send(result) {
							warn!("Failed to send query result to dispatcher: {:?}", e);
						}
					},
					_ => {} // Ignore other queries
				}}

				// Quit signal - clean shutdown
				AppEvent::Quit => {
					debug!("Storage actor received Quit signal");
					break;
				}

				// Ignore events we don't care about
				_ => {}
			}
		}

		info!("Storage actor thread stopped");
	}

	/// Executes a database query against the engine.
	fn handle_query(engine: &mut DatabaseEngine, id: Uuid, sender: Uuid, query: &DatabaseQuery) -> AppEvent {
		match query {
			DatabaseQuery::GetTrend{ name } => { engine.get_trend(id, sender, name) }
		}
	}
}

impl Actor for DatabaseRuntime {
	fn sender(&self) -> UnboundedSender<AppEvent> {
		self.actor_tx.clone()
	}

	fn shutdown(&mut self) {
		// Send quit signal to trigger clean shutdown
		let _ = self.actor_tx.send(AppEvent::Quit);

		// Wait for the thread to finish
		if let Some(handle) = self.thread_handle.take() {
			debug!("Waiting for storage actor thread to finish");
			if let Err(e) = handle.join() {
				error!("Storage actor thread panicked: {:?}", e);
			}
		}
	}
}

impl Drop for DatabaseRuntime {
	fn drop(&mut self) {
		self.shutdown();
	}
}
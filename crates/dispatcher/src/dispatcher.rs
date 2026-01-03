//! Central dispatcher for the Flux architecture.
//!
//! The dispatcher is the heart of the event system:
//! 1. Receives events from all sources (UI, actors, etc.)
//! 2. Applies reducers to update state
//! 3. Broadcasts events to registered actors
//!
//! The dispatcher runs on the main tokio runtime thread.

use common::events::AppEvent;
use common::traits::Actor;

use tokio::sync::mpsc::{self, UnboundedSender, UnboundedReceiver};
use tracing::{debug, trace};

/// Dispatcher: central event hub for the Flux architecture.
pub struct Dispatcher {
	/// Sender for submitting events to the dispatcher.
	tx: UnboundedSender<AppEvent>,
	/// Receiver for processing incoming events.
	rx: UnboundedReceiver<AppEvent>,
	/// Senders to all registered actors - events are broadcast to all.
	actors: Vec<UnboundedSender<AppEvent>>,
}

impl Dispatcher {
	/// Creates a new dispatcher with the given initial state and reducer.
	///
	/// Returns the dispatcher instance. Use `sender()` to get a clone of the
	/// event sender for passing to actors and other event sources.
	pub fn new() -> Self {
		// Unbounded channel - we accept backpressure at the actor level instead
		let (tx, rx) = mpsc::unbounded_channel();

		Self {
			tx,
			rx,
			actors: Vec::new(),
		}
	}

	/// Registers an actor with the dispatcher.
	///
	/// The actor will receive all dispatched events - it's responsible
	/// for filtering which events it cares about.
	pub fn register_actor<A: Actor>(&mut self, actor: &A) {
		self.actors.push(actor.sender());
		debug!("Registered actor, total actors: {}", self.actors.len());
	}

	/// Returns a sender that can be used to submit events to the dispatcher.
	///
	/// This is typically passed to actors so they can send results back,
	/// and to UI components for user-initiated events.
	pub fn sender(&self) -> UnboundedSender<AppEvent> {
		self.tx.clone()
	}

	/// Tries to receive and process a single event without blocking.
	///
	/// Returns `true` if an event was processed, `false` if no event was available.
	/// Useful when integrating with other event loops.
	pub fn try_process_one(&mut self) -> bool {
		match self.rx.try_recv() {
			Ok(event) => {
				self.process_event(event);
				true
			}
			Err(_) => false,
		}
	}
	
	/// Processes a single event through the dispatch cycle.
	///
	/// This is the core Flux flow:
	/// 1. Reduce: Update state based on the event
	/// 2. Notify: Broadcast to all registered actors
	fn process_event(&mut self, event: AppEvent) {
		trace!("Processing event: {:?}", event);
		
		// Notify - broadcast to all actors
		// We don't wait for actors to process - they handle events async
		for sender in &self.actors {
			// If send fails, the actor has been dropped - we'll clean up later
			let _ = sender.send(event.clone());
		}
	}
}
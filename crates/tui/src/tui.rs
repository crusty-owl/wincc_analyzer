//! Main TUI module - handles terminal UI rendering and input.
//!
//! The TUI acts as an actor in the Flux architecture:
//! - Receives AppEvents from dispatcher (state changes, results)
//! - Translates user input (TerminalEvents) into AppEvents
//! - Renders UI based on current state from dispatcher

mod components;
mod terminal;
pub mod error;
mod router;
pub mod model;

use tokio::sync::mpsc::{ UnboundedSender };
use crossterm::event::{ KeyCode, KeyModifiers };
use tracing::{debug, error, info};

use common::queries::prelude::*;
use common::events::{AppEvent, UiEvent};
use common::channel::ChannelHandle;
use common::traits::{Actor, Reducer};

use crate::terminal::{ Terminal, TerminalEvent };
use crate::router::Router;
use crate::error::TuiError;
use crate::model::{UiStore};




/// TUI Actor - handles terminal UI rendering and user input.
///
/// The TUI is unique among actors:
/// - It doesn't have its own thread (runs on main thread)
/// - It owns a Terminal which DOES have its own thread for event capture
/// - It translates low-level TerminalEvents -> high-level AppEvents
/// - It renders based on state received from dispatcher
pub struct Tui<R> {
	/// Terminal backend with its own event capture thread
	terminal: Terminal,
	/// Router for managing UI screens and navigation
	router: Router,
	/// UI Store
	store: UiStore,
	/// Reducer
	reducer: R,
	/// Actor handle
	actor: ChannelHandle<AppEvent>,
	/// Sender to submit AppEvents to the dispatcher
	dispatcher_tx: UnboundedSender<AppEvent>,

	// /// Receiver for AppEvents from dispatcher (for state updates)
	// actor_rx: Option<UnboundedReceiver<AppEvent>>,
	// /// Sender for the dispatcher to send us events
	// actor_tx: UnboundedSender<AppEvent>,
}

/// Trait bound implementation for Tui
impl<R: Reducer<UiStore>> Tui<R> {
	/// Creates a new TUI actor.
	///
	/// # Arguments
	/// * `dispatcher_tx` - Sender to emit AppEvents to the dispatcher
	///
	/// # Errors
	/// Returns error if terminal initialization fails.
	pub fn new(dispatcher_tx: UnboundedSender<AppEvent>, reducer: R) -> Result<Self, TuiError> {
		let terminal = Terminal::new()?;
		//let (actor_tx, actor_rx) = tokio::sync::mpsc::unbounded_channel();

		info!("TUI created");

		Ok(Self {
			terminal,
			router: Router::new(),
			store: UiStore::new(),
			reducer,
			actor: ChannelHandle::new(),
			dispatcher_tx,
		})
	}

	/// Enters terminal mode and starts the event loop.
	pub async fn enter(&mut self) -> Result<(), TuiError> {
		self.terminal.enter()?;
		info!("TUI entered terminal mode");
		Ok(())
	}


	/// Main event processing loop.
	///
	/// This should be called from the main async loop using tokio::select!
	/// to handle both terminal events and app events concurrently.
	///
	/// Returns true if the TUI should continue running, false if it should exit.
	pub async fn process_events(&mut self) -> Result<bool, TuiError> {

		tokio::select! {
            // Handle incoming AppEvents from dispatcher (snapshots, results)
            Some(app_event) = self.actor.next() => {
				self.reducer.reduce(&mut self.store, &app_event);
                self.handle_app_event(app_event);
                Ok(true)
            }

            // Handle low-level terminal events from terminal thread
            Some(term_event) = self.terminal.next_event() => {
                self.handle_terminal_event(term_event)
            }

            // else => {
            //     // Both channels closed
            //     Ok(false)
            // }
        }
	}

	/// Handles incoming AppEvents from the dispatcher.
	///
	/// These events update our cached views for rendering.
	fn handle_app_event(&mut self, event: AppEvent) {
		match event {
			AppEvent::Query(query) => self.handle_query_event(query),

			AppEvent::Quit => {
				self.terminal.exit().expect("Failed to exit");
			}
			// Ignore events we don't need to cache
			_ => {}
		}
	}

	fn handle_query_event(&mut self, event: Query) {
		match event {
			Query::Ui { id, sender, query } => {
				if self.store.request.is_empty() {
					let event = UiEvent::AddQueryToStore { id, sender, query };
					let _ = self.actor.send(AppEvent::from(event));
				}
			}
			_ => {}
		}
	}

	/// Handles low-level terminal events from the terminal thread.
	///
	/// Translates TerminalEvents into:
	/// - AppEvents (sent to dispatcher)
	/// - Local actions (rendering, navigation)
	///
	/// Returns false if the application should quit.
	fn handle_terminal_event(&mut self, event: TerminalEvent) -> Result<bool, TuiError> {
		match event {
			TerminalEvent::Init => {
				debug!("Terminal initialized");

				Ok(true)
			}

			TerminalEvent::Quit => {
				debug!("Terminal quit signal");
				// Send Quit AppEvent to dispatcher
				let _ = self.dispatcher_tx.send(AppEvent::Quit);
				Ok(false)
			}

			TerminalEvent::Key(key) => {
				// Build context for router
				let ctx = self.store.ctx();

				// Handle key input through router
				// Router translates component-level events to AppEvents
				if let Some(app_event) = self.router.handle_key_event(key, &ctx) {
					// Send AppEvent to dispatcher
					let _ = self.dispatcher_tx.send(app_event);
				}

				// Global keybindings (not handled by router)
				match key.code {
					KeyCode::Char('q') if key.modifiers.contains(KeyModifiers::CONTROL)  => {
						// TODO: Add confirmation if work in progress
						let _ = self.dispatcher_tx.send(AppEvent::Quit);
						return Ok(false);
					}
					_ => {}
				}

				Ok(true)
			}

			TerminalEvent::Render => {
				// Frame tick - render current state
				self.render()?;
				Ok(true)
			}

			TerminalEvent::Paste(text) => {
				debug!("Paste event: {} chars", text.len());
				// Handle paste if current component supports it
				Ok(true)
			}

			TerminalEvent::Error => {
				error!("Terminal error event");
				Ok(true)
			}
		}
	}

	/// Renders the current UI state.
	///
	/// Called on TerminalEvent::Render (at frame_rate) and on resize.
	fn render(&mut self) -> Result<(), TuiError> {


		// Build context for components
		let ctx = self.store.ctx();


		// let ctx = state;
		// Call draw() on terminal to render the UI
		self.terminal.draw(|f| {
			// Get Rect to pass into the router
			let r = f.area();
			// Use router to render current screen
			self.router.render(f, r, &ctx);
		})?;

		Ok(())
	}


}
/// Non trait bound implementation for Tui
impl<R> Tui<R> {
	/// Exits terminal mode and cleans up.
	pub fn exit(&mut self) -> Result<(), TuiError> {
		self.terminal.exit()?;
		info!("TUI exited terminal mode");
		Ok(())
	}
}

impl<R> Actor for Tui<R> {
	fn sender(&self) -> UnboundedSender<AppEvent> {
		self.actor.sender()
	}

	fn shutdown(&mut self) {
		let _ = self.actor.send(AppEvent::Quit);
		// Terminal cleanup happens in exit() or Drop
	}
}

impl<R> Drop for Tui<R> {
	fn drop(&mut self) {
		// Ensure we exit terminal mode
		let _ = self.exit();
	}
}





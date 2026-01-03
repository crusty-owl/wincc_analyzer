//! Main application entry point.
//!
//! Sets up the Flux architecture with:
//! - Dispatcher on the main tokio runtime
//! - Storage actor in a dedicated sync thread
//! - Extension actor in a dedicated async thread
//! - Parser actor spawning blocking tasks on-demand
//! - TUI event handling integrated with the main loop
// mod dispatcher;
mod error;
mod app_logger;

use tui::model::UiReducer;
use tui::Tui;
use extension::ExtensionRuntime;
use database::DatabaseRuntime;
use parser::actor::ParserActor;
use common::events::AppEvent;
use dispatcher::Dispatcher;

use tracing::{info, error};

use crate::app_logger::AppLogger;
use crate::error::AppError;

/// Main entry point - runs on tokio runtime.
///
/// The tokio runtime provides:
/// - Async event handling for TUI
/// - spawn_blocking for parser tasks
/// - Channel operations that work across async/sync boundaries
#[tokio::main]
async fn main() -> Result<(), AppError> {
	let _logger = AppLogger::new();

	info!("Starting WinCC Analyser");

	// // Create the application state at the top level
	// // This is the single source of truth - owned here, borrowed by dispatcher and TUI
	// let mut state = UiState::new();

	// Create the central dispatcher with an initial state and reducer
	let mut dispatcher = Dispatcher::new();

	// Create actors - each gets a sender to communicate back to dispatcher
	// Storage Actor: Dedicated sync thread for database operations
	let database_runtime = DatabaseRuntime::new(dispatcher.sender());
	dispatcher.register_actor(&database_runtime);

	// Extension Actor: Dedicated async thread for WASM execution
	let extension_runtime = ExtensionRuntime::new(dispatcher.sender())?;
	dispatcher.register_actor(&extension_runtime);

	// Parser Actor: Spawns blocking tasks on-demand (no dedicated thread)
	let mut parser_actor = ParserActor::new(dispatcher.sender());
	dispatcher.register_actor(&parser_actor);

	// TUI Actor: Caches views of actor data for rendering
	let mut tui = Tui::new(dispatcher.sender(), UiReducer)?;
	dispatcher.register_actor(&tui);
	tui.enter().await?;

	info!("All actors initialized, starting main loop");


	loop {
		tokio::select! {
            // Process TUI events (TerminalEvents from terminal thread + AppEvents from dispatcher)

            result = tui.process_events() => {
                match result {
                    Ok(true) => {
                        // Continue running
                    }
                    Ok(false) => {
                        // Quit signal from TUI
                        info!("TUI signaled quit");
                        break;
                    }
                    Err(e) => {
                        error!("TUI error: {}", e);
                        break;
                    }
                }
            }

            // Process dispatcher events
            // This runs the Flux cycle: receive event -> reduce state -> notify actors
            _ = async {
                dispatcher.try_process_one();
                // Small yield to prevent busy-spinning
                tokio::task::yield_now().await;
            } => {}

			_ = async {parser_actor.process_events().await;} => {}
        }
	}

	// Cleanup
	info!("Shutting down...");

	tui.exit()?;

	// Send quit to all actors
	let _ = dispatcher.sender().send(AppEvent::Quit);

	// Give actors time to shut down
	tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;

	// Drop in order
	drop(parser_actor);
	drop(extension_runtime);
	drop(database_runtime);
	drop(tui);

	info!("Shutdown complete");
	Ok(())
}

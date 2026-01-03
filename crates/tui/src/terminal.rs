//! Terminal subsystem
//!
//! This module is responsible for:
//! - Initializing and shutting down the terminal (raw mode + alternate screen)
//! - Rendering UI frames using `ratatui`
//! - Capturing user input events via `crossterm`
//! - Emitting terminal-related events to the rest of the application
//!
//! # Lifecycle
//!
//! The terminal follows a strict lifecycle:
//!
//! 1. [`Terminal::new`] – construct terminal state
//! 2. [`Terminal::enter`] – enable raw mode, enter alternate screen, start event loop
//! 3. Repeated calls to [`Terminal::draw`] and [`Terminal::next_event`]
//! 4. [`Terminal::exit`] – gracefully shut down and restore the terminal
//!
//! # Communication model
//!
//! - Input and render events are produced on a background Tokio task
//! - Events are forwarded through an unbounded MPSC channel
//! - Consumers poll events via [`Terminal::next_event`]
//!
//! # Shutdown guarantees
//!
//! On shutdown, the terminal will:
//! - Cancel the event loop
//! - Attempt a graceful task shutdown
//! - Abort the task if it does not exit in a bounded time
//! - Restore the terminal to a usable state (raw mode disabled, screen restored)

use std::io::{Stdout, stdout};

use ratatui::backend::CrosstermBackend as Backend;
use ratatui::{Frame, Terminal as TuiTerminal};
use crossterm::terminal::{ enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen };
use crossterm::event::{ EventStream, Event, KeyEvent, KeyEventKind };
use crossterm::execute;
use tokio::sync::mpsc::{ UnboundedSender };
use tokio::task::JoinHandle;
use tokio::time::{Duration, interval};
use tokio_util::sync::CancellationToken;
use futures::{ FutureExt, StreamExt };
use tracing::{ info, error };

use common::channel::ChannelHandle;

use crate::error::TuiError;


/// Events emitted by the terminal subsystem.
///
/// These events represent either user input or internal terminal signals
/// (such as render ticks).
pub enum TerminalEvent {
	/// Sent once after the terminal event loop starts.
	Init,

	/// Indicates the terminal should shut down.
	Quit,

	/// Emitted on a fixed interval to trigger UI redraws.
	Render,

	/// Emitted when an unrecoverable terminal error occurs.
	Error,

	/// Paste event containing the pasted string.
	Paste(String),

	/// A key press event.
	Key(KeyEvent),
}

/// Terminal abstraction responsible for UI rendering and input handling.
///
/// Internally, this struct owns:
/// - A `ratatui::Terminal` instance
/// - A background Tokio task producing events
/// - A cancellation token used for cooperative shutdown
///
/// The terminal is **not usable** until [`Terminal::enter`] is called.
pub struct Terminal {
	terminal: TuiTerminal<Backend<Stdout>>,
	thread_handle: Option<JoinHandle<()>>,
	channel_handle: ChannelHandle<TerminalEvent>,
	cancellation_token: CancellationToken,
	frame_rate: f64,
}

impl Terminal {
	/// Create a new terminal instance.
	///
	/// This does **not** modify the terminal state yet. Raw mode and the
	/// alternate screen are only enabled when [`Terminal::enter`] is called.
	pub fn new() -> Result<Self, TuiError> {
		let terminal = TuiTerminal::new(Backend::new(stdout()))?;
		Ok(Self {
			terminal,
			thread_handle: None,
			channel_handle: ChannelHandle::new(),
			cancellation_token: CancellationToken::new(),
			frame_rate: 60.0,
		})
	}

	/// Enter raw mode and the alternate screen, then start the event loop.
	///
	/// After this call:
	/// - The terminal is fully owned by the application
	/// - Input events and render ticks begin flowing
	pub fn enter(&mut self) -> Result<(), TuiError> {
		info!("Enabling terminal raw mode");
		enable_raw_mode()?;

		info!("Entering alternate screen");
		execute!(stdout(), EnterAlternateScreen)?;

		info!("Terminal successfully initialized");

		self.start();
		Ok(())
	}
	/// Retrieve the next terminal event.
	///
	/// This method asynchronously waits until an event is available.
	pub async fn next_event(&mut self) -> Option<TerminalEvent> {
		self.channel_handle.next().await
	}

	/// Render a frame using the provided draw closure.
	///
	/// This is typically called in response to [`TerminalEvent::Render`].
	pub fn draw<F>(&mut self, f: F) -> Result<(), TuiError>
	where
		F: FnOnce(&mut Frame),
	{
		self.terminal.draw(f)?;

		Ok(())
	}


	/// Gracefully shut down the terminal and restore the previous state.
	///
	/// This method is **idempotent** and safe to call multiple times.
	///
	/// Guarantees:
	/// - Raw mode is disabled
	/// - Alternate screen is exited
	/// - Background tasks are stopped or aborted
	pub fn exit(&mut self) -> Result<(), TuiError> {
		info!("Shutting down terminal");

		self.stop()?;

		if crossterm::terminal::is_raw_mode_enabled()? {
			self.terminal.flush()?;
			execute!(stdout(), LeaveAlternateScreen)?;
			crossterm::terminal::disable_raw_mode()?;
		}

		info!("Terminal shutdown complete");
		Ok(())
	}

	/// Stop the terminal event loop.
	///
	/// Attempts a graceful shutdown first, then aborts the task if it
	/// does not exit within a bounded time window.
	pub fn stop(&self) -> Result<(), TuiError> {
		self.cancel();

		if let Some(task) = &self.thread_handle {
			let mut counter = 0;

			while !task.is_finished() {
				std::thread::sleep(Duration::from_millis(1));
				counter += 1;

				if counter > 50 {
					info!("Event loop did not exit in time, aborting task");
					task.abort();
				}

				if counter > 100 {
					error!("Failed to abort terminal task after 100ms");
					break;
				}
			}
		}

		Ok(())
	}

	/// Start the background event loop task.
	fn start(&mut self) {
		self.init_cancellation_token();

		let tx = self.channel_handle.sender();
		let frame_rate = self.frame_rate;

		self.thread_handle = Some(tokio::spawn(async move {
			Self::async_main(frame_rate, tx).await;
		}));
	}

	/// Main asynchronous event loop.
	///
	/// Produces:
	/// - Render ticks at a fixed frame rate
	/// - Keyboard and paste events from `crossterm`
	async fn async_main(frame_rate: f64, tx: UnboundedSender<TerminalEvent>) {
		// Set up an event stream and interval for to render a frame
		let mut stream = EventStream::new();
		let mut interval = interval(Duration::from_secs_f64(1.0 / frame_rate));

		tx.send(TerminalEvent::Init).expect("failed to send init event");

		loop {
			let event = tokio::select! {
				_ = interval.tick() => TerminalEvent::Render,
				maybe_event = stream.next().fuse() => match maybe_event {
					Some(Ok(event)) => match event {
						Event::Key(key) if key.kind == KeyEventKind::Press => TerminalEvent::Key(key),
						Event::Paste(s) => TerminalEvent::Paste(s.to_string()),
						_ => continue,
					}
					Some(Err(_)) => TerminalEvent::Error,
					None => break,
				}

			};

			if tx.send(event).is_err() {
				break;
			}
		}
	}

	/// Reset and recreate the cancellation token.
	fn init_cancellation_token(&mut self) {
		self.cancel();
		self.cancellation_token = CancellationToken::new();
	}

	/// Signal cancellation to all listeners.
	fn cancel(&self) {
		self.cancellation_token.cancel();
	}
}

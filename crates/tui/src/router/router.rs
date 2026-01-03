//! Router module - manages UI screens and navigation.
//!
//! The router:
//! - Determines which screen/component to display
//! - Routes input events to the active component
//! - Translates ComponentEvents into AppEvents

use crossterm::event::KeyEvent;
use ratatui::prelude::{Frame, Rect};
use uuid::Uuid;
use tracing::debug;
use chrono::{NaiveTime, Timelike};

use common::events::{AppEvent, ExtensionEvent, ParserEvent, UiEvent};
use common::queries::{IntoResultEvent, QueryResult, UiQuery};
use common::message::UiMessage;
use crate::components::prelude::*;
use crate::router::layout::app_layout;
use crate::router::traits::View;
use crate::model::ctx;

use super::file_select::FileSelectView;
use super::loading::LoadingView;
use super::analysis::AnalysisView;

#[derive(Debug,Copy, Clone)]
pub enum AppRoute {
	Analysis,
	FileSelect,
	Loading,
}

pub struct Router {
	// Static header component
	header: Header,

	// Routed views
	analysis: AnalysisView,
	file_select: FileSelectView,
	loading: LoadingView,
}

impl Router {
	pub fn new() -> Self {
		Self {

			header: Header::new(),

			analysis: AnalysisView::new(),
			file_select: FileSelectView::new(),
			loading: LoadingView::new(),
		}
	}


	/// Renders the current screen/component.
	///
	/// # Arguments
	/// * `frame` - Ratatui frame to render into
	/// * `area` - Rectangle area to render in
	/// * `ctx` - Context with state and cached data
	pub fn render(&mut self, f: &mut Frame, r: Rect, ctx: &ctx) {
		// Build layout
		let layout = app_layout(r);


		// render the header
		self.header.render(f, layout.header, &HeaderProps::from(ctx));

		// render the body with the active view
		match ctx.state.main_route {
			AppRoute::Analysis => self.analysis.render(f, layout.body, ctx),
			AppRoute::FileSelect => self.file_select.render(f, layout.body, ctx),
			AppRoute::Loading => self.loading.render(f, layout.body, ctx),
		}
	}

	/// Handles a key event and returns an AppEvent if the input triggers an action.
	///
	/// # Arguments
	/// * `key` - The key event from the terminal
	/// * `ctx` - Context with cached data for rendering and event handling
	///
	/// # Returns
	/// Some(AppEvent) if the key event should trigger an app-level action,
	/// None if the event was handled purely locally.
	pub fn handle_key_event(&mut self, key: KeyEvent, ctx: &ctx) -> Option<AppEvent> {
		// Delegate to active view
		let component_event = match ctx.state.main_route {
			AppRoute::Analysis => self.analysis.handle_key_event(key, ctx),
			AppRoute::FileSelect => self.file_select.handle_key_event(key, ctx),
			AppRoute::Loading => self.loading.handle_key_event(key, ctx),
		}?;

		// Translate ComponentEvent -> AppEvent
		let app_event = self.translate_component_event(component_event);

		if let Some(ref event) = app_event {
			debug!("Router translated ComponentEvent to: {:?}", event);
		}

		app_event
	}

	/// Translates a ComponentEvent into an AppEvent.
	///
	/// This is where UI-level events become application-level events
	/// that flow through the dispatcher.
	fn translate_component_event(&self, event: ComponentEvent) -> Option<AppEvent> {
		match event {
			// Switch focus to another component
			ComponentEvent::SwitchFocus => {
				Some(AppEvent::from(UiEvent::SwitchFocus))
			}
			// Execute the selected extension
			ComponentEvent::SelectedExtension(uuid) => {
				Some(AppEvent::from(ExtensionEvent::Execute {
					id: Uuid::new_v4(),
					extension_id: uuid,
				}))
			}
			//
			ComponentEvent::SelectedTrend {id, sender, raw} => {
				Some(QueryResult::Trend(raw).into_result(id, sender))
			}
			//
			ComponentEvent::SelectedDate {id, sender, raw} => {
				Some(QueryResult::Date(raw).into_result(id, sender))
			}
			//
			ComponentEvent::ArgumentSelected {id, sender,query, raw } => {
				match query{
					UiQuery::GetFloat(_) => {
						// normalize input
						let normalized = raw.trim().replace(",", ".");

						match normalized.parse::<f64>(){
							Ok(value) => Some(QueryResult::Float(value).into_result(id, sender)),
							Err(_) => Some(AppEvent::from(UiEvent::Message(UiMessage::FormatErrorFloat)))
						}
					}
					UiQuery::GetTime(_) => {
						let result = NaiveTime::parse_from_str(&raw, "%H:%M:%S")
							.or(NaiveTime::parse_from_str(&raw, "%H:%M"));

						match result {
							Ok(time) => {
								let micros = time.num_seconds_from_midnight() as i64 * 1_000_000;
								Some(QueryResult::Time(micros).into_result(id, sender))
							},
							Err(_) => Some(AppEvent::from(UiEvent::Message(UiMessage::FormatErrorTime)))
						}
					}
					_ => None
				}
			}
			//
			ComponentEvent::ArgumentError(_) => {
				// Error is displayed locally, no AppEvent needed
				None
			}
			//
			ComponentEvent::SelectedFilePath(path) => {
				Some(AppEvent::from(ParserEvent::StartRequest {
					id: Uuid::new_v4(),
					path: path.into(),
				}))
			}
		}
	}
}




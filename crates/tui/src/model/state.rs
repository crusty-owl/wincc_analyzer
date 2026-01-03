//!  TODO Create docs

use uuid::Uuid;

use common::message::UiMessage;

use crate::model::ResultState;
use crate::router::{AppRoute, InputRoute, PaneFocus};

/// UiState: the central state for the TUI.
///
/// It keeps track of the current navigation (routes), user selections,
/// and the progress of ongoing operations (like parsing).
#[derive(Debug, Clone)]
pub struct UiState {
	/// Current active main route (e.g., File selection, Analysis)
	pub main_route: AppRoute,
	/// Current active input route (e.g., Extension list, Argument input)
	pub input_route: InputRoute, 
	/// Pane focus
	pub pane_focus: PaneFocus,
	
	pub result: ResultState,

	
	

	/// Flag indicating if the application should terminate
	pub should_quit: bool,
	/// ID of the current background operation (e.g., parsing task)
	pub work_id: Option<Uuid>,
	/// Optional message to display in the UI (e.g., error messages)
	pub ui_message: Option<UiMessage>,

	pub progress: Option<f64>,


}

impl UiState {
	/// Creates a new `UiState` with default values.
	pub fn new() -> Self {
		Self {
			main_route: AppRoute::FileSelect,
			input_route: InputRoute::ExtensionList,
			pane_focus: PaneFocus::Input,
			result: ResultState::Loading,
			should_quit: false,
			work_id: None,
			ui_message: None,
			progress: None,

		}
	}

	pub fn assign_work_id(&mut self, id: &Uuid) {
		match self.work_id {
			Some(_) => return,
			None => {self.work_id = Some(*id);},
		}
	}

	pub fn reset_work_id(&mut self) {
		self.work_id = None;
	}
}


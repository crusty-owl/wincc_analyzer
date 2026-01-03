use crossterm::event::KeyEvent;
use ratatui::prelude::{Frame, Rect, Widget};

use crate::components::prelude::ComponentEvent;
use crate::router::traits::View;
use crate::router::layout::analysis_layout;
use crate::router::focus::PaneFocus;
use crate::model::ctx;

use super::InputPaneView;
use super::ResultPaneView;



pub struct AnalysisView {
	input: InputPaneView,
	result: ResultPaneView,
}

impl View for  AnalysisView {
type Msg = ComponentEvent;

	fn new() -> Self {
		Self {
			input: InputPaneView::new(),
			result: ResultPaneView::new(),
		}
	}
	fn handle_key_event(&mut self, key: KeyEvent, ctx: &ctx) -> Option<Self::Msg> {
		match ctx.state.pane_focus {
			PaneFocus::Input => self.input.handle_key_event(key, ctx),
			PaneFocus::Result => self.result.handle_key_event(key, ctx),
		}
	}

	fn render(&mut self, f: &mut Frame, r: Rect, ctx: &ctx) {
		let layout = analysis_layout(r);

		self.result.render(f, layout.result, ctx);
		self.input.render(f, layout.input, ctx);
	}
}
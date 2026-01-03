use crossterm::event::KeyEvent;
use ratatui::prelude::{Frame, Rect};

use crate::components::prelude::*;
use crate::router::traits::View; 
use crate::model::ctx;

#[derive(Debug, Clone)]
pub enum InputRoute {
	ExtensionList,
	TrendList,
	DateList,
	ArgumentInput,
	Confirmation,
}

pub struct InputPaneView {

	// routed components
	extension_list: ExtensionList,
	trend_list: TrendList,
	date_list: DateList,
	argument_input: ArgumentInput,
	confirmation: Confirmation,
}

impl View for InputPaneView {
	type Msg = ComponentEvent;
	fn new() -> Self {
		Self {
			extension_list: ExtensionList::new(),
			trend_list: TrendList::new(),
			date_list: DateList::new(),
			argument_input: ArgumentInput::new(),
			confirmation: Confirmation::new(),
		}
	}
	fn handle_key_event(&mut self, key: KeyEvent, ctx: &ctx) -> Option<Self::Msg> {
		match ctx.state.input_route {
			InputRoute::ExtensionList => self.extension_list.handle_key_event(key, &ExtensionListProp::from(ctx)),
			InputRoute::TrendList => self.trend_list.handle_key_event(key, &TrendListProps::from(ctx)),
			InputRoute::DateList => self.date_list.handle_key_event(key, &DateListProps::from(ctx)),
			InputRoute::ArgumentInput => self.argument_input.handle_key_event(key, &ArgumentInputProps::from(ctx)),
			InputRoute::Confirmation => self.confirmation.handle_key_event(key, &ConfirmationsProps::from(ctx)),
		}
	}
	fn render(&mut self, f: &mut Frame, r: Rect, ctx: &ctx) {
		match ctx.state.input_route {
			InputRoute::ExtensionList => self.extension_list.render(f, r, &ExtensionListProp::from(ctx)),
			InputRoute::TrendList => self.trend_list.render(f, r, &TrendListProps::from(ctx)),
			InputRoute::DateList => self.date_list.render(f, r, &DateListProps::from(ctx)),
			InputRoute::ArgumentInput => self.argument_input.render(f, r, &ArgumentInputProps::from(ctx)),
			InputRoute::Confirmation => self.confirmation.render(f, r, &ConfirmationsProps::from(ctx)),
		}
	}


}
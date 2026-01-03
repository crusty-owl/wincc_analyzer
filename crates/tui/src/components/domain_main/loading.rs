use crate::components::component_builder::*;

use common::message::UiMessage;

use ratatui::prelude::{Constraint, Direction, Layout, Rect};
use ratatui::widgets::{Gauge, Paragraph};

const LOADING_TEXT: &str = " （ ^_^）o自 Loading Data 自o（^_^ ) ";

pub struct LoadingProps {
	msg: Option<UiMessage>,
	progress: Option<f64>,
}

impl Props for LoadingProps {}

impl<'a> From<&'a ctx<'a>> for LoadingProps {
	fn from(ctx: &'a ctx<'a>) -> Self {
		Self {
			msg: ctx.state.ui_message,
			progress: ctx.state.progress,
		}
	}
}



pub struct Loading;

impl Component for Loading {
	type Props<'a> = LoadingProps;
	type Msg = ComponentEvent;
	fn new() -> Self {
		Self {}
	}
}

impl ComponentInput for Loading {
	fn handle_key_event<'a>(&mut self, _key: KeyEvent, _props: &Self::Props<'a>) -> Option<Self::Msg> {
		None
	}
}

impl ComponentRender for Loading {
	fn render<'a>(&mut self, f: &mut Frame, r: Rect, props: &Self::Props<'a>) {
		// Create the block
		let block = styled_block(false);
		f.render_widget(block,r);

		// Vertical centering
		let vertical = Layout::default()
			.direction(Direction::Vertical)
			.constraints([
				Constraint::Percentage(45),
				Constraint::Length(3), // text
				Constraint::Length(1), // spacing
				Constraint::Length(1), // progress bar
				Constraint::Percentage(45),
			])
			.split(r);

		// Create rows with padding
		let text_row = Layout::default()
			.direction(Direction::Horizontal)
			.constraints([
				Constraint::Percentage(20),
				Constraint::Percentage(60),
				Constraint::Percentage(20),
			])
			.split(vertical[1]);

		let progress_row = Layout::default()
			.direction(Direction::Horizontal)
			.constraints([
				Constraint::Percentage(20),
				Constraint::Percentage(60),
				Constraint::Percentage(20),
			])
			.split(vertical[3]);

		// Create containers
		let text_container = text_row[1];
		let progress_container = progress_row[1];


		let paragraph = Paragraph::new(LOADING_TEXT)
			.style(header_style())
			.alignment(Alignment::Center);

		let gauge = Gauge::default()
			.gauge_style(Style::default().fg(BLOCK_FG))
			.ratio(props.progress.unwrap_or(0.0));

		// call render on all widgets
		f.render_widget(paragraph, text_container);
		f.render_widget(gauge, progress_container);
	}

}
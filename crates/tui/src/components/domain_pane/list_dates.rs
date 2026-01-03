
use ratatui::widgets::{List, ListItem, ListState, Paragraph};

use common::types::DateEntry;

use crate::components::component_builder::*;
use crate::router::PaneFocus;
use crate::model::{Cache, UiRequest};

const TEXT_UNINITIALIZED: &str = "Loading...";
const TEXT_EMPTY: &str = "No dates found";
const TEXT_TITLE: &str = "| Select Date |";

pub struct DateListProps<'a> {
	pub request: &'a UiRequest,
	pub items: &'a Cache<Vec<DateEntry>>,
	pub focus: &'a PaneFocus,
}

impl<'a> Props for DateListProps<'a> {}

impl<'a> From<&ctx<'a>> for DateListProps<'a> {
	fn from(ctx: &ctx<'a>) -> Self {
		Self {
			request: &ctx.request,
			items: &ctx.cache.dates,
			focus: &ctx.state.pane_focus,
		}
	}
}



pub struct DateList {
	state: ListState,
}

impl Component for DateList {
	type Props<'a> = DateListProps<'a>;
	type Msg = ComponentEvent;
	fn new() -> Self {
		let mut state = ListState::default();
		state.select(Some(0));
		Self { state }
	}
}

impl ComponentInput for DateList {
	fn handle_key_event<'a>(&mut self, key: KeyEvent, props: &Self::Props<'a>) -> Option<Self::Msg> {
		match key.code {
			KeyCode::Down => {
				self.state.scroll_down_by(1);
				None
			}
			KeyCode::Up => {
				self.state.scroll_up_by(1);
				None
			}
			KeyCode::Tab => {
				Some(ComponentEvent::SwitchFocus)
			}
			KeyCode::Enter => {
				if let Some(idx) = self.state.selected()
					&& let Some(raw) = props.items.id_at(idx)
					&& let Some((id, sender)) = props.request.get_request()
				{
					Some(ComponentEvent::SelectedDate { id, sender, raw })
				} else {
					None
				}
			}
			_ => None
		}
	}
}

impl ComponentRender for DateList {
	fn render<'a>(&mut self, f: &mut Frame, r: Rect, props: &Self::Props<'a>) {

		let block = styled_block(props.focus.is_input()).title(TEXT_TITLE);


		match props.items {
			Cache::Uninitialized => {
				let widget = self.build_message(TEXT_UNINITIALIZED).block(block);

				f.render_widget(widget, r);
			}
			Cache::Empty => {
				let widget = self.build_message(TEXT_EMPTY).block(block);
				f.render_widget(widget, r);
			}
			Cache::Ready(items) => {
				let list = self.build_list(items).block(block);
				f.render_stateful_widget(list, r, &mut self.state);
			}
		}
	}
}


impl DateList {
	fn build_list<'a>(&mut self, extensions: &'a Vec<DateEntry>) -> List<'a> {

		let  items: Vec<ListItem> = extensions
			.iter()
			.map(|item| {
				let name = item.display.format("%Y-%m-%d").to_string();
				ListItem::new(name)
			})
			.collect();

		List::new(items)
			.highlight_style(
				Style::default()
					.add_modifier(Modifier::BOLD)
					.fg(TEXT_FG_HIGHLIGHT)
			)
			.highlight_symbol("> ")
	}

	fn build_message<'a>(&mut self, text: &'a str) -> Paragraph<'a> {
		Paragraph::new(text)
			.style(Style::default().fg(TEXT_FG))
			.alignment(Alignment::Center)

	}
}
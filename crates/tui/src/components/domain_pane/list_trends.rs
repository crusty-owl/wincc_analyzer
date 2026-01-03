use ratatui::widgets::{List, ListItem, ListState, Paragraph};
use ratatui::layout::{Constraint, Direction, Layout};

use common::types::{ TrendEntry };

use crate::components::component_builder::*;
use crate::model::{Cache, UiRequest};
use crate::router::PaneFocus;

const TEXT_UNINITIALIZED: &str = "Loading...";
const TEXT_EMPTY: &str = "No trends found";
const TEXT_TITLE: &str = " Select Trend ";
const TEXT_FILTER: &str = " Filter ";

pub struct TrendListProps<'a> {
	pub request: &'a UiRequest,
	pub items: &'a Cache<Vec<TrendEntry>>,
	pub focus: &'a PaneFocus,
}

impl<'a> Props for TrendListProps<'a> {}

 impl<'a> From<&ctx<'a>> for TrendListProps<'a> {
	 fn from(ctx: &ctx<'a>) -> Self {
		 Self {
			 request: &ctx.request,
			 items: &ctx.cache.trends,
			 focus: &ctx.state.pane_focus,
		 }
	 }
 }
pub struct TrendList {
	list_state: ListState,
	filter_state: InputFieldState,
}

 impl Component for TrendList {
	 type Props<'a> = TrendListProps<'a>;
	 type Msg = ComponentEvent;
	 fn new() -> Self {
		 Self { list_state: ListState::default(), filter_state: InputFieldState::new() }
	 }
 }


impl ComponentInput for TrendList {
	fn handle_key_event<'a>(&mut self, key: KeyEvent, props: &Self::Props<'a>) -> Option<Self::Msg> {
		match key.code {
			KeyCode::Down => {
				self.list_state.scroll_down_by(1);
				None
			}
			KeyCode::Up => {
				self.list_state.scroll_up_by(1);
				None
			}
			KeyCode::Left => {
				self.filter_state.handle_cursor_bw();
				None
			}
			KeyCode::Right => {
				self.filter_state.handle_cursor_fw();
				None
			}
			KeyCode::Backspace => {
				self.filter_state.handle_backspace();
				None
			}
			KeyCode::Delete => {
				self.filter_state.handle_delete();
				None
			}
			KeyCode::Char(c) => { self.filter_state.handle_char(c); None }
			KeyCode::Tab => { Some(ComponentEvent::SwitchFocus) }
			KeyCode::Enter => {
				if let Some(idx) = self.list_state.selected()
					&& let Some(raw) = props.items.id_at(idx)
					&& let Some((id, sender)) = props.request.get_request()
				{
					Some(ComponentEvent::SelectedTrend { id, sender, raw: raw as u32 })
				} else {
					None
				}
			}
			_ => None
		}
	}
}

 /// TODO Implement
 impl ComponentRender for TrendList {
	 fn render<'a>(&mut self, f: &mut Frame, r: Rect, props: &Self::Props<'a>) {
		 // Main outer block
		 let block = styled_block(props.focus.is_input()).title(TEXT_TITLE);
		 let inner = block.inner(r);
		 f.render_widget(block, r);

		 // Split into upper (list) and lower (filter input) sections
		 let chunks = Layout::default()
			 .direction(Direction::Vertical)
			 .constraints([
				 Constraint::Min(3),      // List takes the remaining space
				 Constraint::Length(3),   // Filter input has fixed height
			 ])
			 .split(inner);

		 let list_area = chunks[0];
		 let filter_area = chunks[1];

		 // Render filter input (nested inside main block)
		 let filter_block = Block::default()
			 .borders(Borders::TOP)
			 .title(TEXT_FILTER);

		 let filter_text = Paragraph::new(self.filter_state.display_input())
			 .block(filter_block);
		 f.render_widget(filter_text, filter_area);



		 match props.items {
			 Cache::Uninitialized => {
				 let widget = self.build_message(TEXT_UNINITIALIZED);

				 f.render_widget(widget, list_area);
			 }
			 Cache::Empty => {
				 let widget = self.build_message(TEXT_EMPTY);
				 f.render_widget(widget, list_area);
			 }
			 Cache::Ready(items) => {
				 let list = self.build_list(items);
				 f.render_stateful_widget(list, list_area, &mut self.list_state);
			 }
		 }
	 }
 }


impl TrendList {
	fn build_list<'a>(&mut self, extensions: &'a Vec<TrendEntry>) -> List<'a> {
		// Check if state is none if so set it to something and the first entry
		if self.list_state.selected().is_none() {
			self.list_state.select(Some(0));
		}

		let filter_normalized = self.filter_state.value().to_lowercase();

		let items: Vec<ListItem> = extensions
			.iter()
			.filter(|item| {
				if filter_normalized.is_empty() {
					true
				} else {
					item.name.to_lowercase().contains(&filter_normalized)
				}
			})
			.map(|item|{
				let name = item.name.as_ref();
				ListItem::new(name)
			})
			.collect();


		// let items: Vec<ListItem> = extensions
		// 	.iter()
		// 	.map(|item| {
		// 		let name = item.name.as_ref();
		// 		ListItem::new(name)
		// 	})
		// 	.collect();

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
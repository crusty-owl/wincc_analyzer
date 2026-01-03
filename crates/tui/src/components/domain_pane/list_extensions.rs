use ratatui::widgets::{List, ListItem, ListState, Paragraph};

use common::types::ExtensionEntry;

use crate::components::component_builder::*;
use crate::model::Cache;
use crate::router::PaneFocus;

const TEXT_UNINITIALIZED: &str = "Loading...";
const TEXT_EMPTY: &str = "No extensions found";
const TEXT_TITLE: &str = "| Select Operation |";

pub struct ExtensionListProp<'a> {
	pub items: &'a Cache<Vec<ExtensionEntry>>,
	pub focus: &'a PaneFocus,
}

impl<'a> Props for ExtensionListProp<'a> {}

impl<'a> From<&ctx<'a>> for ExtensionListProp<'a> {
	fn from(ctx: &ctx<'a>) -> Self {
		Self {
			items: &ctx.cache.extensions,
			focus: &ctx.state.pane_focus,
		}
	}
}



pub struct ExtensionList {
	state: ListState,
}

impl Component for ExtensionList {
	type Props<'a> = ExtensionListProp<'a>;
	type Msg = ComponentEvent;
	fn new() -> Self {
		let mut state = ListState::default();
		state.select(Some(0));
		Self { state }
	}
}

impl ComponentInput for ExtensionList {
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
				match props.items {
					Cache::Ready(items) => {
						let id = props.items.id_at(self.state.selected()?);
						match id {
							Some(id) => Some(ComponentEvent::SelectedExtension(id)),
							None => None
						}
					}
					_ => None
				}
			}
			_ => None
		}
	}
}

impl ComponentRender for ExtensionList {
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


impl ExtensionList {
	fn build_list<'a>(&mut self, extensions: &'a Vec<ExtensionEntry>) -> List<'a> {

		let  items: Vec<ListItem> = extensions
			.iter()
			.map(|item| {
				let name = item.name.as_ref();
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
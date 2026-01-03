use crate::components::component_builder::*;
use ratatui::widgets::TableState;
use crate::components::domain_pane::ExtensionListProp;
use crate::router::PaneFocus;

const TEXT_HEADER: &str = " Results ";

pub struct ResultProps<'a> {
	placeholder: &'a str,
	focus: &'a PaneFocus,
}

impl<'a> Props for ResultProps<'a> {}

impl<'a> From<&ctx<'a>> for ResultProps<'a> {
	fn from(ctx: &ctx<'a>) -> Self {
		Self {
			placeholder: "placeholder text",
			focus: &ctx.state.pane_focus,
		}
	}
}


pub struct Result {
	state: TableState,
}

impl Component for Result {
	type Props<'a> = ResultProps<'a>;
	type Msg = ComponentEvent;
	fn new() -> Self {
		Self { state: TableState::new() }
	}
}

impl ComponentInput for Result {
	fn handle_key_event<'a>(&mut self, key: KeyEvent, props: &Self::Props<'a>) -> Option<Self::Msg> {
		match key.code {
			KeyCode::Tab => { Some(ComponentEvent::SwitchFocus)}
			_ => None
		}
	}
}
/// TODO Implement 
impl ComponentRender for Result {
	fn render<'a>(&mut self, f: &mut Frame, r: Rect, props: &Self::Props<'a>) {
		// Create the block and render it
		let block = styled_block(props.focus.is_result()).title(TEXT_HEADER);
		let inner = block.inner(r);
		f.render_widget(block,r);


	}
}
use crate::components::component_builder::*;
pub struct ConfirmationsProps<'a> {
	placeholder: &'a str
}
impl<'a> Props for ConfirmationsProps<'_> {}
impl<'a> From<&ctx<'a>> for ConfirmationsProps<'_> {
	fn from(_ctx: &ctx) -> Self {
		Self {
			placeholder: "placeholder text"
		}
	}
}


pub struct Confirmation {

}

impl Component for Confirmation {
	type Props<'a> = ConfirmationsProps<'a>;
	type Msg = ComponentEvent;
	fn new() -> Self {
		Self {

		}
	}
}

impl ComponentInput for Confirmation {
	fn handle_key_event<'a>(&mut self, _key: KeyEvent, _props: &Self::Props<'a>) -> Option<Self::Msg> {
		None
	}
}
/// TODO Implement Confirmation
impl ComponentRender for Confirmation {
	fn render<'a>(&mut self, f: &mut Frame, r: Rect, _props: &Self::Props<'a>) {
		// Create the block
		let block = styled_block(false);
		f.render_widget(block,r);
	}
}
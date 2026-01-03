use crossterm::event::KeyEvent;
use ratatui::prelude::{Frame, Rect};

/// Props Trait: Used to supply a component with data from global stores
/// and rendering modifiers. Props cannot mutate a global state and hold no local state.
pub trait Props: Send + Sync {}

/// UI Component Trait: Used to define a UI component
pub trait Component {
	type Props<'a>: Props
	where Self: 'a;
	type Msg;
	fn new() -> Self;
}

/// UI Component Render Trait: Used to define a UI component that renders data
pub trait ComponentRender: Component {
	fn render<'a>(&mut self, f: &mut Frame, r: Rect, props: &Self::Props<'a>);
}

/// UI Component Input Trait: Used to define a UI component that handles user input
pub trait ComponentInput: Component {
	fn handle_key_event<'a>(&mut self, key: KeyEvent, props: &Self::Props<'a>) -> Option<Self::Msg>;
}

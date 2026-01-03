use uuid::Uuid;
use common::queries::UiQuery;

pub enum ComponentEvent {
	SwitchFocus,
	SelectedExtension(Uuid),
	SelectedTrend {
		id: Uuid,
		sender: Uuid,
		raw: u32,
	},
	SelectedDate{
		id: Uuid,
		sender: Uuid,
		raw: i32,
	},
	ArgumentSelected {
		id: Uuid,
		sender: Uuid,
		query: UiQuery,
		raw: String,
	},
	ArgumentError(String),
	SelectedFilePath(String),

}
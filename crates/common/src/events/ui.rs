
use uuid::Uuid;

use crate::queries::UiQuery;
use crate::message::UiMessage;

#[derive(Debug, Clone, PartialEq)]
pub enum UiEvent {
	// Add query to store
	AddQueryToStore{
		id: Uuid,
		sender: Uuid,
		query: UiQuery
	},
	/// Switch focus to the next component.
	SwitchFocus,
	/// Ui message to the user
	Message(UiMessage)
}
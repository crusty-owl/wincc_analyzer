use uuid::Uuid;
use common::events::AppEvent;
use common::queries::{IntoResultEvent, QueryModifier, QueryResult, UiQuery};

pub struct UiRequest {

	// ID of the query
	pub id: Option<Uuid>,
	// ID of the sender
	pub sender: Option<Uuid>,
	// The query to be executed
	pub query: Option<UiQuery>,
	// The modifier for the query
	pub modifier: Option<QueryModifier>,

}

impl UiRequest {
	pub fn new() -> Self {
		Self {
			id: None,
			sender: None,
			query: None,
			modifier: None,
		}
	}

	pub fn add_request(&mut self, id: Uuid, sender: Uuid, query: UiQuery) -> Option<AppEvent>{
		match self.id {
			None => {
				self.id = Some(id);
				self.sender = Some(sender);
				self.modifier = query.get_modifier();
				self.query = Some(query);
				None
			}
			Some(_) => Some(QueryResult::Error.into_result(id, sender))
		}
	}

	pub fn is_empty(&self) -> bool {
		self.id.is_none()
	}

	pub fn get_request(&self) -> Option<(Uuid, Uuid)> {
		match (&self.id, &self.sender) {
			(Some(id), Some(sender)) => Some((*id, *sender)),
			_ => None
		}
	}

	pub fn get_request_with_query(&self) -> Option<(Uuid, Uuid, UiQuery)> {
		match (&self.id, &self.sender, &self.query) {
			(Some(id), Some(sender), Some(query)) => Some((*id, *sender, query.clone())),
			_ => None
		}
	}
	pub fn contains_request(&self, id: Uuid, sender: Uuid) -> bool {
		self.id == Some(id) && self.sender == Some(sender)
	}

	pub fn remove_request(&mut self) {
		self.id = None;
		self.sender = None;
		self.query = None;
		self.modifier = None;
	}

}
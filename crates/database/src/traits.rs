
use std::sync::Arc;

use uuid::Uuid;

use common::events::AppEvent;


/// Trait for components that can handle database queries.
pub trait Queryable {
	/// Retrieves a trend result for a given name.
	fn get_trend(&self, id: Uuid, sender: Uuid, name: &Arc<str>) -> AppEvent;
}
use uuid::Uuid;

use crate::events::AppEvent;
use crate::queries::Query;

/// Helper trait to wrap a `QueryResult` into an `AppEvent`.
pub trait IntoResultEvent {
	fn into_result(self, id: Uuid, sender: Uuid) -> AppEvent;
}

pub trait IntoQuery {
	fn into_query(self, sender: Uuid) -> Query;
}

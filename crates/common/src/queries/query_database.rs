use std::sync::Arc;
use uuid::Uuid;

use crate::queries::{ Query, QueryModifier, IntoQuery };

/// DatabaseQuery: specific requests to the database layer.
#[derive(Debug, Clone, PartialEq)]
pub enum DatabaseQuery {
	/// Retrieve trend index by its name.
	GetTrend{
		/// Name of the trend to look up
		name: Arc<str>,
	},
}

impl IntoQuery for DatabaseQuery {
	fn into_query(self, sender: Uuid) -> Query {
		Query::Database {
			id: Uuid::new_v4(),
			sender,
			query: self,
		}
	}
}

use uuid::Uuid;

use crate::queries::{IntoQuery, Query, QueryModifier};

#[derive(Debug, Clone, PartialEq)]
pub enum UiQuery {
    GetTrend,
    GetDate,
    GetFloat(QueryModifier),
    GetTime(QueryModifier),
}

impl UiQuery {
    /// Returns a human-readable header for the query.
    pub fn get_header(&self) -> &str {
        match self {
            UiQuery::GetTrend => " Select Trend ",
            UiQuery::GetDate => " Select Date ",
            UiQuery::GetFloat(modifier) => modifier.as_header(),
            UiQuery::GetTime(modifier) => modifier.as_header(),
        }
    }

    pub fn get_modifier(&self) -> Option<QueryModifier> {
        match self {
            UiQuery::GetFloat(modifier) => Some(modifier.clone()),
            UiQuery::GetTime(modifier) => Some(modifier.clone()),
            _ => None,
        }
    }
}

impl IntoQuery for UiQuery {
    fn into_query(self, sender: Uuid) -> Query {
        Query::Ui {
            id: Uuid::new_v4(),
            sender,
            query: self,
        }
    }
}

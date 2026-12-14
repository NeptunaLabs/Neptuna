use serde::Deserialize;
use toasty::{
    schema::Model,
    stmt::{List, Path, Query},
};
use utoipa::{IntoParams, ToSchema};

use crate::filter::Filter;

#[derive(Debug, Deserialize, IntoParams, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SearchParams {
    pub search: Option<String>,
    pub page: Option<u64>,
    pub per_page: Option<u64>,
    pub filter: Option<Filter>,
}

impl SearchParams {
    pub fn search<M>(&self, query: Query<List<M>>, column: Path<M, String>) -> Query<List<M>>
    where
        M: Model,
    {
        match self.search.as_deref().map(str::trim) {
            Some(search) if !search.is_empty() => {
                let search = search
                    .replace('\\', "\\\\")
                    .replace('%', "\\%")
                    .replace('_', "\\_");

                query.filter(column.starts_with(search))
            }
            _ => query,
        }
    }

    pub fn paginate<M>(
        &self,
        query: Query<List<M>>,
        name: Path<M, String>,
        created_at: Path<M, jiff::Timestamp>,
        id: Path<M, String>,
    ) -> Query<List<M>>
    where
        M: Model,
    {
        let query = match self.filter {
            Some(Filter::AtoZ) => query.order_by(name.asc()),
            Some(Filter::ZtoA) => query.order_by(name.desc()),
            Some(Filter::Newest) => query.order_by(created_at.desc()),
            Some(Filter::Oldest) | None => query.order_by(created_at.asc()),
        };

        let query = query.order_by(id.asc());

        if self.page.is_none() && self.per_page.is_none() {
            return query;
        }

        let per_page = self.per_page.unwrap_or(8).clamp(1, 128) as usize;

        let offset = self
            .page
            .unwrap_or(1)
            .max(1)
            .saturating_sub(1)
            .saturating_mul(per_page as u64) as usize;

        query.limit(per_page).offset(offset)
    }
}

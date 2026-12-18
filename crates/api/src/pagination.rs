use crate::error::{ApiError, ApiResult};
use serde::Serialize;
use sqlx::{postgres::PgRow, FromRow, PgPool, Postgres, QueryBuilder};

#[derive(Serialize, utoipa::ToSchema)]
pub struct Paged<T> {
    pub data: Vec<T>,
    pub pagination: PageInfo,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct PageInfo {
    pub page: u32,
    pub per_page: u32,
    pub total: i64,
    pub total_pages: i64,
}

pub struct ListSpec<'a> {
    pub page: Option<u32>,
    pub per_page: Option<u32>,
    pub sort: Option<&'a str>,
    pub order: Option<&'a str>,
}

/// Runs a filtered list twice: once to count and once for the page.
///
/// `build` pushes `FROM ... WHERE ...` with bound parameters. `sortable` maps
/// public sort names to fixed SQL expressions; the first entry is the default.
pub async fn fetch_page<T>(
    db: &PgPool,
    columns: &str,
    build: impl Fn(&mut QueryBuilder<'_, Postgres>),
    sortable: &[(&str, &str)],
    spec: ListSpec<'_>,
) -> ApiResult<Paged<T>>
where
    T: for<'r> FromRow<'r, PgRow> + Send + Unpin,
{
    let page = spec.page.unwrap_or(1).max(1);
    let per_page = spec.per_page.unwrap_or(20).clamp(1, 100);
    let column = match spec.sort {
        None => sortable[0].1,
        Some(name) => sortable.iter().find(|(n, _)| *n == name).map(|(_, c)| *c).ok_or_else(|| {
            let names: Vec<_> = sortable.iter().map(|(n, _)| *n).collect();
            ApiError::BadRequest(format!("sort must be one of: {}", names.join(", ")))
        })?,
    };
    let direction = match spec.order {
        None | Some("desc") => "DESC",
        Some("asc") => "ASC",
        Some(_) => return Err(ApiError::BadRequest("order must be asc or desc".into())),
    };

    let mut count = QueryBuilder::new("SELECT count(*) ");
    build(&mut count);
    let total: i64 = count.build_query_scalar().fetch_one(db).await?;

    let mut query = QueryBuilder::new(format!("SELECT {columns} "));
    build(&mut query);
    query.push(format!(" ORDER BY {column} {direction}, 1 LIMIT "));
    query.push_bind(i64::from(per_page));
    query.push(" OFFSET ");
    query.push_bind(i64::from(page - 1) * i64::from(per_page));
    let data = query.build_query_as::<T>().fetch_all(db).await?;

    let total_pages = (total + i64::from(per_page) - 1) / i64::from(per_page);
    Ok(Paged { data, pagination: PageInfo { page, per_page, total, total_pages } })
}

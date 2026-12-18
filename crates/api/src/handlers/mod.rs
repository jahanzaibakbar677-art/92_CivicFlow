//! HTTP adapters: extract, authorise, delegate, serialise.
pub mod admin;
pub mod auth;
pub mod finance;
pub mod health;
pub mod insight;
pub mod quality;
pub mod requests;
pub mod resources;
pub mod users;
pub mod work_orders;
pub mod workforce;

use crate::error::ApiResult;
use axum::{http::StatusCode, Json};

pub type Reply<T> = ApiResult<Json<T>>;
pub type Created<T> = ApiResult<(StatusCode, Json<T>)>;

pub fn ok<T>(value: T) -> Reply<T> {
    Ok(Json(value))
}

pub fn created<T>(value: T) -> Created<T> {
    Ok((StatusCode::CREATED, Json(value)))
}

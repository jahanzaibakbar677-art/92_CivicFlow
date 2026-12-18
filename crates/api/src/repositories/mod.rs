//! All SQL lives here. Reads take the caller's [`Scope`](crate::extract::Scope)
//! so record visibility cannot be forgotten by a handler.
pub mod admin;
pub mod communication;
pub mod finance;
pub mod identity;
pub mod insight;
pub mod quality;
pub mod requests;
pub mod resources;
pub mod support;
pub mod work_orders;
pub mod workforce;

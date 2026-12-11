//! Platform administration. Every route requires the administrator role, granted only from the
//! console, and a recent sign-in confirmed with a password. Administrators see aggregates and
//! account status, never users' employment records.

pub mod handlers;
pub mod routes;

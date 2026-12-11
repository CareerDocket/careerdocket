//! Accounts: one identity for every product. Sign-in, registration, recovery, verification,
//! account-wide settings, data export and deletion live here, and products receive signed-in
//! users through `products::handoff`.

pub mod handlers;
pub mod routes;

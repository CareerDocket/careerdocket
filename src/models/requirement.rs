use laravel::prelude::*;
use serde::{Deserialize, Serialize};

/// How strongly a posting asks for something, such as a driver's license.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Requirement {
    Required,
    Preferred,
    NotRequired,
    #[default]
    Unknown,
}

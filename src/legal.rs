//! The public legal documents and their versions.
//!
//! The text lives in the Website's pages; this module is the server's record of which version is current. Change a
//! document's `version` only for a material change: users then review the Terms and Privacy Policy again before they
//! next open the App (`TermsAcceptance::is_current`). Editorial fixes that don't change meaning keep the version and update
//! `updated_on`. See docs/legal.md.

use laravel::validation::{Rule, Rules};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    /// Written for maintainer and legal review; not approved and not in effect.
    Draft,
    /// Approved by the operator and in effect from `effective_on`.
    Approved,
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct Document {
    pub title: &'static str,
    pub path: &'static str,
    /// The identifier recorded when a user accepts or is shown the document. Server-controlled, never user input.
    pub version: &'static str,
    pub status: Status,
    /// `None` until the document is approved.
    pub effective_on: Option<&'static str>,
    pub updated_on: &'static str,
}

pub const TERMS: Document = Document {
    title: "Terms of Service",
    path: "/terms",
    version: "2026-12-14-draft",
    status: Status::Draft,
    effective_on: None,
    updated_on: "2026-12-14",
};

pub const PRIVACY: Document = Document {
    title: "Privacy Policy",
    path: "/privacy",
    version: "2026-12-14-draft",
    status: Status::Draft,
    effective_on: None,
    updated_on: "2026-12-14",
};

/// An explanation of the security model, not an agreement: nobody accepts it.
pub const SECURITY: Document = Document {
    title: "Security",
    path: "/security",
    version: "2026-12-14-draft",
    status: Status::Draft,
    effective_on: None,
    updated_on: "2026-12-14",
};

const CHANGED: &str = "This document changed while you were reading it. Please review the current version.";

/// Rules for a form that accepts the Terms: the versions it was shown must be the ones in effect now, so nobody is
/// recorded as accepting a version they didn't see.
pub fn current_version_rules(rules: Rules) -> Rules {
    rules
        .field(
            "terms_version",
            [Rule::required(), Rule::one_of([TERMS.version]).message(CHANGED)],
        )
        .field(
            "privacy_policy_version",
            [Rule::required(), Rule::one_of([PRIVACY.version]).message(CHANGED)],
        )
}

//! The public legal documents and their versions.
//!
//! The text lives in the Website's pages; this module is the server's record of which version is current. Only the
//! Terms of Service are accepted: change `TERMS.version` for a material change and users accept again before they next
//! use the App (`TermsAcceptance::is_current`). The Privacy Policy is versioned so each acceptance records which version
//! was presented, but a new Privacy Policy version doesn't ask anyone to accept anything. The Security page is
//! information, not an agreement, and has no version. See docs/legal.md.

use laravel::validation::{Rule, Rules};
use serde::Serialize;

use crate::config::legal::Operator;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    /// Not yet approved by the maintainer and not in effect.
    Draft,
    /// Approved by the maintainer and in effect from `effective_on`.
    Approved,
}

/// A versioned legal document: the Terms of Service or the Privacy Policy.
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

/// An information page that is kept up to date as things change, without versions or approval.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct Page {
    pub title: &'static str,
    pub path: &'static str,
    pub updated_on: &'static str,
}

pub const TERMS: Document = Document {
    title: "Terms of Service",
    path: "/terms",
    version: "2026-12-15",
    status: Status::Approved,
    effective_on: Some("2026-12-15"),
    updated_on: "2026-12-15",
};

pub const PRIVACY: Document = Document {
    title: "Privacy Policy",
    path: "/privacy",
    version: "2026-12-15",
    status: Status::Approved,
    effective_on: Some("2026-12-15"),
    updated_on: "2026-12-15",
};

pub const SECURITY: Page = Page {
    title: "Security",
    path: "/security",
    updated_on: "2026-12-15",
};

/// Why `documents` can't be published as approved with this operator, if anything stops them. An approved document
/// must have an effective date and must name who operates the service and how to contact them; drafts may leave those
/// out. The documents' text is checked for unresolved placeholders by the test suite (tests/legal.rs).
pub fn publication_problems(documents: &[Document], operator: &Operator) -> Vec<String> {
    let mut problems = Vec::new();

    for document in documents.iter().filter(|document| document.status == Status::Approved) {
        if document.effective_on.is_none() {
            problems.push(format!("the {} is approved but has no effective date", document.title));
        }
        if operator.name.is_none() {
            problems.push(format!(
                "the {} is approved but CAREERDOCKET_OPERATOR_NAME is not set",
                document.title
            ));
        }
        if operator.contact.is_none() {
            problems.push(format!(
                "the {} is approved but CAREERDOCKET_LEGAL_CONTACT is not set",
                document.title
            ));
        }
    }

    problems
}

const CHANGED: &str = "This document changed while you were reading it. Please review the current version.";

/// Rules for a form that accepts the Terms: the versions it was shown must be the ones in effect now, so nobody is
/// recorded as accepting Terms, or being shown a Privacy Policy, that they didn't see.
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

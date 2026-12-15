use laravel::model::{BelongsTo, create, model};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::legal;
use crate::models::User;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum AcceptanceContext {
    /// Accepted on the registration form.
    Registration,
    /// Accepted by an existing account, when the Terms were new to it or materially changed.
    Review,
}

/// One acceptance of the Terms of Service. Rows are only ever added, so earlier acceptances stay as history.
///
/// `privacy_policy_version` records which Privacy Policy was presented alongside the Terms. Acknowledging the policy
/// is not consent to optional processing; CareerDocket has no optional processing to consent to.
#[model]
pub struct TermsAcceptance {
    pub id: Uuid,
    pub user_id: Uuid,
    pub terms_version: String,
    pub privacy_policy_version: String,
    pub context: AcceptanceContext,
    pub accepted_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

impl TermsAcceptance {
    /// Records that `user` accepted the current Terms, with the server's versions and clock.
    pub async fn record(user: &User, context: AcceptanceContext) -> laravel::Result<Self> {
        create!(TermsAcceptance {
            user,
            terms_version: legal::TERMS.version,
            privacy_policy_version: legal::PRIVACY.version,
            context,
            accepted_at: laravel::now(),
        })
        .await
    }

    /// Whether `user` has accepted the Terms in effect now, with the Privacy Policy in effect now presented alongside
    /// them. A new version of either document asks the user to review them again.
    pub async fn is_current(user: &User) -> laravel::Result<bool> {
        Self::query()
            .filter(
                Self::user_id.eq(user.id)
                    & Self::terms_version.eq(legal::TERMS.version)
                    & Self::privacy_policy_version.eq(legal::PRIVACY.version),
            )
            .exists()
            .await
    }

    pub async fn latest(user: &User) -> laravel::Result<Option<Self>> {
        Self::query()
            .filter(Self::user_id.eq(user.id))
            .order_by(Self::accepted_at.desc())
            .first()
            .await
    }
}

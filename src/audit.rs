//! Security audit events, recorded with Spatie Activitylog in the `security` log.
//!
//! These complement, and never replace, the domain history on applications. Properties must
//! never include passwords, tokens, or employment details...

use laravel::str::Uuid;
use spatie_activitylog::{ActivityLog, ModelRef};

pub const LOG: &str = "security";

pub async fn record(
    event: &str,
    description: &str,
    causer: Option<Uuid>,
    subject: Option<Uuid>,
) -> laravel::Result<()> {
    let log = laravel::resolve::<ActivityLog>().await?;
    let mut pending = log.activity().in_log(LOG).event(event);

    if let Some(id) = causer {
        pending = pending.by(ModelRef::new("user", id));
    }
    if let Some(id) = subject {
        pending = pending.on(ModelRef::new("user", id));
    }

    pending.log(description).await?;

    Ok(())
}

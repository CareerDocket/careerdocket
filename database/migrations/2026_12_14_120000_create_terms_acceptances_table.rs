use laravel::db::Transaction;

/// Starts empty: nobody who registered before the Terms existed is recorded as having accepted them.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("terms_acceptances", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("user_id").constrained().cascade_on_delete();
            table.string("terms_version").length(64);
            table.string("privacy_policy_version").length(64);
            table.string("context").length(32);
            table.timestamp("accepted_at");
            table.timestamps();

            // One row per account and pair of versions, so concurrent submissions can't record the same acceptance twice.
            table.unique(["user_id", "terms_version", "privacy_policy_version"]);
        })
        .await
}

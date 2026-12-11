use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("assistance_providers", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("user_id").constrained().cascade_on_delete();
            table.string("organization_name");
            table.string("program_name").nullable();
            table.string("kind").length(32).default("other");
            table.string("representative_name").nullable();
            table.string("email").nullable();
            table.string("phone").length(64).nullable();
            table.date("started_on").nullable();
            table.date("ended_on").nullable();
            table.text("notes").nullable();
            table.timestamps();

            table.index(["user_id", "organization_name"]);
        })
        .await?;

    tx.schema()
        .create("assistance_activities", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("user_id").constrained().cascade_on_delete();
            table.foreign_uuid("assistance_provider_id").constrained().cascade_on_delete();
            table.string("kind").length(32).default("other");
            table.date("occurred_on");
            table.text("description").nullable();
            table.timestamps();

            table.index(["assistance_provider_id", "occurred_on"]);
        })
        .await?;

    tx.schema()
        .create("referrals", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("user_id").constrained().cascade_on_delete();
            table.foreign_uuid("opportunity_id").constrained().cascade_on_delete();
            table.foreign_uuid("assistance_provider_id").nullable().constrained().null_on_delete();
            table.string("source").length(32).default("agency");
            table.string("referring_representative").nullable();
            table.date("referred_on");
            table.string("suitability").length(32).default("not_evaluated");
            table.text("not_applied_reason").nullable();
            table.text("notes").nullable();
            table.timestamps();

            table.index(["user_id", "referred_on"]);
            table.index(["opportunity_id"]);
        })
        .await
}

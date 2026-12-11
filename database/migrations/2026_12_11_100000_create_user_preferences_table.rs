use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.timestamp("suspended_at").nullable();
        })
        .await?;

    tx.schema()
        .create("user_preferences", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("user_id").unique().constrained().cascade_on_delete();
            table.string("timezone").length(64).default("UTC");
            table.string("locale").length(16).default("en");
            table.string("currency").length(3).default("USD");
            table.string("date_format").length(32).default("%b %-d, %Y");
            table.string("appearance").length(16).default("system");
            table.jsonb("preferred_employment_types").default("[]");
            table.jsonb("preferred_workplace_arrangements").default("[]");
            table.jsonb("target_job_titles").default("[]");
            table.integer("follow_up_after_days").default(7);
            table.integer("response_threshold_days").default(14);
            table.boolean("email_reminders").default(false);
            table.boolean("in_app_reminders").default(true);
            table.timestamps();
        })
        .await
}

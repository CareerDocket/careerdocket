use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("reminders", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("user_id").constrained().cascade_on_delete();
            table.foreign_uuid("job_application_id").nullable().constrained().cascade_on_delete();
            table.foreign_uuid("interview_id").nullable().constrained().cascade_on_delete();
            table.string("kind").length(32).default("custom");
            table.string("title");
            table.text("notes").nullable();
            table.timestamp("due_at");
            table.timestamp("completed_at").nullable();
            table.timestamp("notified_at").nullable();
            table.string("automation_key").nullable();
            table.timestamps();

            table.index(["user_id", "completed_at", "due_at"]);
            table.unique(["user_id", "automation_key"]);
        })
        .await
}

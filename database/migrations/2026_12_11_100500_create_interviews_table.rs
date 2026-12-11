use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("interviews", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("user_id").constrained().cascade_on_delete();
            table.foreign_uuid("job_application_id").constrained().cascade_on_delete();
            table.timestamp("scheduled_at");
            table.string("timezone").length(64).default("UTC");
            table.integer("duration_minutes").nullable();
            table.string("kind").length(32).default("video");
            table.string("stage").nullable();
            table.string("status").length(32).default("scheduled");
            table.text("interviewers").nullable();
            table.string("location").nullable();
            table.string("meeting_url").length(2048).nullable();
            table.text("preparation_notes").nullable();
            table.text("questions_asked").nullable();
            table.text("follow_up_notes").nullable();
            table.string("outcome").nullable();
            table.date("expected_response_on").nullable();
            table.string("thank_you_status").length(16).default("not_sent");
            table.timestamps();

            table.index(["user_id", "scheduled_at"]);
            table.index(["job_application_id", "scheduled_at"]);
        })
        .await
}

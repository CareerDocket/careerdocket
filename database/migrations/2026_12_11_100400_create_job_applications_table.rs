use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("job_applications", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("user_id").constrained().cascade_on_delete();
            table.foreign_uuid("opportunity_id").constrained().cascade_on_delete();
            table.foreign_uuid("employer_id").constrained().cascade_on_delete();
            table.foreign_uuid("campaign_id").nullable().constrained().null_on_delete();
            table.string("status").length(32).default("applied");
            table.date("submitted_on").nullable();
            table.string("method").length(32).default("company_website");
            table.string("referral_source").nullable();
            table.string("resume_version").nullable();
            table.string("cover_letter_version").nullable();
            table.text("notes").nullable();
            table.date("expected_response_on").nullable();
            table.date("follow_up_on").nullable();
            table.date("closed_on").nullable();
            table.text("closing_reason").nullable();
            table.text("offer_details").nullable();
            table.boolean("reminders_enabled").default(true);
            table.timestamps();

            table.index(["user_id", "status"]);
            table.index(["user_id", "submitted_on"]);
            table.index(["user_id", "employer_id"]);
            table.index(["user_id", "campaign_id"]);
        })
        .await?;

    tx.schema()
        .create("application_status_changes", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("user_id").constrained().cascade_on_delete();
            table.foreign_uuid("job_application_id").constrained().cascade_on_delete();
            table.string("from_status").length(32).nullable();
            table.string("to_status").length(32);
            table.timestamp("effective_at");
            table.text("explanation").nullable();
            table.foreign_uuid("recorded_by_id").nullable().references("users").null_on_delete();
            table.timestamps();

            table.index(["job_application_id", "effective_at"]).name("status_changes_application_effective_index");
        })
        .await?;

    tx.schema()
        .create("application_activities", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("user_id").constrained().cascade_on_delete();
            table.foreign_uuid("job_application_id").constrained().cascade_on_delete();
            table.foreign_uuid("employer_contact_id").nullable().constrained().null_on_delete();
            table.string("kind").length(32);
            table.string("response_type").length(16).default("not_a_response");
            table.timestamp("occurred_at");
            table.text("description").nullable();
            table.string("follow_up_action").nullable();
            table.date("follow_up_on").nullable();
            table.timestamps();

            table.index(["job_application_id", "occurred_at"]).name("activities_application_occurred_index");
            table.index(["user_id", "response_type", "occurred_at"]).name("activities_user_response_occurred_index");
        })
        .await
}

use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("campaigns", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("user_id").constrained().cascade_on_delete();
            table.string("name");
            table.text("description").nullable();
            table.date("starts_on");
            table.date("ends_on").nullable();
            table.string("status").length(32).default("active");
            table.text("goals").nullable();
            table.integer("target_application_count").nullable();
            table.integer("target_interview_count").nullable();
            table.text("notes").nullable();
            table.timestamps();

            table.index(["user_id", "status"]);
        })
        .await
}

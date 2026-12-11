use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("employers", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("user_id").constrained().cascade_on_delete();
            table.string("name");
            table.string("normalized_name");
            table.string("website").length(2048).nullable();
            table.string("careers_url").length(2048).nullable();
            table.string("industry").nullable();
            table.string("headquarters").nullable();
            table.string("company_size").length(64).nullable();
            table.text("notes").nullable();
            table.timestamps();

            table.unique(["user_id", "normalized_name"]);
        })
        .await?;

    tx.schema()
        .create("employer_contacts", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("user_id").constrained().cascade_on_delete();
            table.foreign_uuid("employer_id").constrained().cascade_on_delete();
            table.string("name");
            table.string("job_title").nullable();
            table.string("email").nullable();
            table.string("phone").length(64).nullable();
            table.string("linkedin_url").length(2048).nullable();
            table.text("notes").nullable();
            table.timestamps();

            table.index(["user_id", "employer_id"]);
        })
        .await
}

use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("opportunities", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("user_id").constrained().cascade_on_delete();
            table.foreign_uuid("employer_id").constrained().cascade_on_delete();
            table.foreign_uuid("campaign_id").nullable().constrained().null_on_delete();
            table.string("title");
            table.text("description").nullable();
            table.string("posting_url").length(2048).nullable();
            table.string("posting_reference").nullable();
            table.string("posting_source").nullable();
            table.string("discovery_channel").length(32).default("independent");
            table.date("discovered_on");
            table.date("posted_on").nullable();
            table.date("deadline_on").nullable();
            table.string("employment_type").length(32).default("full_time");
            table.string("seniority").nullable();
            table.string("workplace_arrangement").length(32).default("unspecified");
            table.string("location").nullable();
            table.decimal("salary_min", 12, 2).nullable();
            table.decimal("salary_max", 12, 2).nullable();
            table.string("salary_currency").length(3).nullable();
            table.string("salary_interval").length(16).nullable();
            table.string("education_requirement").length(16).default("unknown");
            table.string("experience_requirement").length(16).default("unknown");
            table.string("certification_requirement").length(16).default("unknown");
            table.text("requirement_details").nullable();
            table.string("driving_duties_requirement").length(16).default("unknown");
            table.string("drivers_license_requirement").length(16).default("unknown");
            table.string("personal_vehicle_requirement").length(16).default("unknown");
            table.string("commute_transportation_requirement").length(16).default("unknown");
            table.string("travel_requirement").length(16).default("unknown");
            table.string("security_clearance_requirement").length(16).default("unknown");
            table.string("work_authorization_requirement").length(16).default("unknown");
            table.string("pursuit_status").length(32).default("considering");
            table.text("not_pursuing_reason").nullable();
            table.text("notes").nullable();
            table.timestamps();

            table.index(["user_id", "discovered_on"]);
            table.index(["user_id", "employer_id"]);
            table.index(["user_id", "campaign_id"]);
        })
        .await
}

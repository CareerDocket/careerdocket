use laravel::db::Transaction;

const DEFAULT_CATEGORIES: [(&str, &str); 15] = [
    ("driving_required", "Driving required"),
    ("drivers_license_required", "Driver's license required"),
    ("personal_vehicle_required", "Personal vehicle required"),
    ("transportation_accessibility", "Transportation accessibility"),
    ("travel_requirements", "Travel requirements"),
    ("geographic_restrictions", "Geographic restrictions"),
    ("schedule_conflicts", "Schedule conflicts"),
    ("education_requirements", "Education requirements"),
    ("experience_requirements", "Experience requirements"),
    ("certification_requirements", "Certification requirements"),
    ("compensation", "Compensation"),
    ("physical_requirements", "Physical requirements"),
    ("security_clearance", "Security clearance"),
    ("work_authorization", "Work authorization"),
    ("other", "Other"),
];

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("barrier_categories", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("user_id").nullable().constrained().cascade_on_delete();
            table.string("key").length(64).nullable().unique();
            table.string("name");
            table.timestamps();

            table.unique(["user_id", "name"]);
        })
        .await?;

    let start = laravel::now().timestamp();

    // Staggered creation times keep the defaults in this order in pick lists...
    for (position, (key, name)) in DEFAULT_CATEGORIES.into_iter().enumerate() {
        let id = laravel::str::uuid7();
        let now = start.checked_add(laravel::time::SignedDuration::from_millis(position as i64))?;
        laravel::db::query!(
            tx,
            "INSERT INTO barrier_categories (id, key, name, created_at, updated_at)
             VALUES ({id}, {key}, {name}, {now}, {now})"
        )
        .insert()
        .await?;
    }

    tx.schema()
        .create("employment_barriers", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("user_id").constrained().cascade_on_delete();
            table.foreign_uuid("barrier_category_id").constrained().restrict_on_delete();
            table.foreign_uuid("opportunity_id").nullable().constrained().cascade_on_delete();
            table.foreign_uuid("job_application_id").nullable().constrained().cascade_on_delete();
            table.text("description");
            table.date("identified_on");
            table.string("information_source").nullable();
            table.string("requirement_basis").length(16).default("explicit");
            table.boolean("prevented_application").default(false);
            table.boolean("prevented_interview").default(false);
            table.boolean("prevented_employment").default(false);
            table.date("resolved_on").nullable();
            table.text("notes").nullable();
            table.timestamps();

            table.index(["user_id", "identified_on"]);
            table.index(["user_id", "barrier_category_id"]);
        })
        .await
}

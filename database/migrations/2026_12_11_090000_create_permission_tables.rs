use laravel::db::Transaction;

/// Builds the package's tables from `models::Role`, whose UUID keys make every key column a UUID...
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    spatie_permission::migrate_for::<crate::models::Role>(tx).await
}

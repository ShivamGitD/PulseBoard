use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("job_applications", |table| {
            table.boolean("follow_up_due").default(false);
        })
        .await
}

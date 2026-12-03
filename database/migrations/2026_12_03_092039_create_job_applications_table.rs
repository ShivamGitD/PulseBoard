use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("job_applications", |table| {
            table.id();
            table.string("company");
            table.string("role");
            table.string("stack").default("Rust / Full-Stack");
            table.string("status").default("applied");
            table.string("job_url").nullable();
            table.timestamps();
        })
        .await
}

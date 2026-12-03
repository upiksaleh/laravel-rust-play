use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("activities", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("causer_id").nullable().references("users").null_on_delete();
            table.string("event");
            table.ip_address("ip_address").nullable();
            table.text("user_agent").nullable();
            table.timestamps();

            table.index(["user_id"]);
        })
        .await
}

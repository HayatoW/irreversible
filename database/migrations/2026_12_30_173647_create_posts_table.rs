use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("posts", |table| {
            table.uuid("id").primary();
            table.text("title");
            table.text("summary");
            table.text("body");
            table.text("slug").unique();
            table.date("publish_date");
            table.timestamps();
        })
        .await
}

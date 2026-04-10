use sqlx::mysql::MySqlPool;
use sqlx::{database, query};

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let database_url = "mysql://root:localhost:3306/campus_express_db";
    let pool = MySqlPool::connect(database_url).await?;

    sqlx::query("SELECT 1").execute(&pool).await?;
    println!("Database connected success.");
    Ok(())
}

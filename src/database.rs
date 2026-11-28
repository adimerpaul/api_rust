use sqlx::migrate::MigrateDatabase;
use sqlx::mysql::MySqlPoolOptions;
use sqlx::{MySql, MySqlPool};
use std::env;

pub async fn conectar() -> MySqlPool {
    // Arma la URL con los datos del .env (igual que Laravel)
    let url = format!(
        "mysql://{}:{}@{}:{}/{}",
        env::var("DB_USERNAME").unwrap(),
        env::var("DB_PASSWORD").unwrap(),
        env::var("DB_HOST").unwrap(),
        env::var("DB_PORT").unwrap(),
        env::var("DB_DATABASE").unwrap(),
    );

    // Si la base de datos no existe, la crea
    if !MySql::database_exists(&url).await.unwrap() {
        println!("Creando base de datos...");
        MySql::create_database(&url).await.unwrap();
    }

    let db = MySqlPoolOptions::new()
        .max_connections(5)
        .connect(&url)
        .await
        .expect("No se pudo conectar a MySQL");

    // Corre las migraciones de la carpeta /migrations (como php artisan migrate)
    sqlx::migrate!().run(&db).await.expect("Error en las migraciones");

    println!("Conectado a MySQL");
    db
}

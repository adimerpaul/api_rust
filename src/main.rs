mod controllers;
mod database;
mod errors;
mod jwt;
mod models;
mod routes;

#[tokio::main]
async fn main() {
    // 1. Leer el archivo .env
    dotenvy::dotenv().ok();

    // 2. Conectar a MySQL (crea la base y corre migraciones)
    let db = database::conectar().await;

    // 3. Cargar las rutas
    let app = routes::rutas(db);

    // 4. Levantar el servidor (como php artisan serve)
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("Servidor en http://127.0.0.1:3000");
    axum::serve(listener, app).await.unwrap();
}

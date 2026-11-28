use axum::extract::State;
use axum::response::Html;
use axum::Json;
use serde_json::{json, Value};
use sqlx::MySqlPool;

// GET /  -> página HTML para probar la API (se mete dentro del binario)
pub async fn pagina() -> Html<&'static str> {
    Html(include_str!("../../static/index.html"))
}

// GET /api  -> información de la API (para saber si está viva)
pub async fn index(State(db): State<MySqlPool>) -> Json<Value> {
    // Prueba rápida de la base de datos
    let base_de_datos = match sqlx::query("SELECT 1").execute(&db).await {
        Ok(_) => "conectada",
        Err(_) => "sin conexión",
    };

    Json(json!({
        "nombre": "mi_api",
        "version": env!("CARGO_PKG_VERSION"), // toma la versión del Cargo.toml
        "estado": "funcionando",
        "base_de_datos": base_de_datos,
        "hora_servidor": chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
        "rutas": {
            "publicas": [
                "POST /api/register",
                "POST /api/login"
            ],
            "protegidas (Bearer token)": [
                "GET    /api/me",
                "POST   /api/logout",
                "GET    /api/tokens",
                "DELETE /api/tokens",
                "DELETE /api/tokens/{id}",
                "GET    /api/usuarios",
                "POST   /api/usuarios",
                "PUT    /api/usuarios/{id}",
                "GET    /api/usuarios/eliminados",
                "GET    /api/usuarios/{id}",
                "DELETE /api/usuarios/{id}",
                "PUT    /api/usuarios/{id}/restore",
                "GET    /api/audits"
            ]
        }
    }))
}

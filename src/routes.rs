use crate::controllers::{auth_controller, usuario_controller};
use crate::jwt;
use axum::routing::{get, post, put};
use axum::{middleware, Router};
use sqlx::MySqlPool;

// Equivalente a routes/api.php
pub fn rutas(db: MySqlPool) -> Router {
    // Rutas públicas
    let publicas = Router::new()
        .route("/api/register", post(auth_controller::register))
        .route("/api/login", post(auth_controller::login));

    // Rutas protegidas (necesitan token)
    let protegidas = Router::new()
        .route("/api/me", get(auth_controller::me))
        .route("/api/usuarios", get(usuario_controller::index))
        .route("/api/usuarios/eliminados", get(usuario_controller::eliminados))
        .route("/api/usuarios/{id}", get(usuario_controller::show).delete(usuario_controller::destroy))
        .route("/api/usuarios/{id}/restore", put(usuario_controller::restore))
        .route_layer(middleware::from_fn(jwt::auth));

    publicas.merge(protegidas).with_state(db)
}

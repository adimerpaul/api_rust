use crate::auth;
use crate::controllers::{audit_controller, auth_controller, home_controller, token_controller, usuario_controller};
use axum::routing::{delete, get, post, put};
use axum::{middleware, Router};
use sqlx::MySqlPool;

// Equivalente a routes/api.php
pub fn rutas(db: MySqlPool) -> Router {
    // Rutas públicas
    let publicas = Router::new()
        .route("/", get(home_controller::pagina)) // página HTML de pruebas
        .route("/api", get(home_controller::index)) // info de la API en JSON
        .route("/api/register", post(auth_controller::register))
        .route("/api/login", post(auth_controller::login));

    // Rutas protegidas (necesitan token) -> middleware('auth:sanctum')
    let protegidas = Router::new()
        .route("/api/me", get(auth_controller::me))
        .route("/api/logout", post(auth_controller::logout))
        // Tokens / sesiones
        .route("/api/tokens", get(token_controller::index).delete(token_controller::destroy_all))
        .route("/api/tokens/{id}", delete(token_controller::destroy))
        // Usuarios
        .route("/api/usuarios", get(usuario_controller::index).post(usuario_controller::store))
        .route("/api/usuarios/eliminados", get(usuario_controller::eliminados))
        .route(
            "/api/usuarios/{id}",
            get(usuario_controller::show)
                .put(usuario_controller::update)
                .delete(usuario_controller::destroy),
        )
        .route("/api/usuarios/{id}/restore", put(usuario_controller::restore))
        // Auditoría
        .route("/api/audits", get(audit_controller::index))
        .route_layer(middleware::from_fn_with_state(db.clone(), auth::auth));

    publicas.merge(protegidas).with_state(db)
}

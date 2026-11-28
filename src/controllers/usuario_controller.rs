use crate::errors::AppError;
use crate::models::usuario::Usuario;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::Json;
use serde_json::json;
use sqlx::MySqlPool;

fn no_encontrado() -> AppError {
    AppError::new(StatusCode::NOT_FOUND, "Usuario no encontrado")
}

// GET /api/usuarios
pub async fn index(State(db): State<MySqlPool>) -> Result<impl IntoResponse, AppError> {
    let usuarios = Usuario::todos(&db).await?;
    Ok(Json(usuarios))
}

// GET /api/usuarios/eliminados
pub async fn eliminados(State(db): State<MySqlPool>) -> Result<impl IntoResponse, AppError> {
    let usuarios = Usuario::eliminados(&db).await?;
    Ok(Json(usuarios))
}

// GET /api/usuarios/{id}
pub async fn show(State(db): State<MySqlPool>, Path(id): Path<u64>) -> Result<impl IntoResponse, AppError> {
    let usuario = Usuario::buscar(&db, id).await?.ok_or_else(no_encontrado)?;
    Ok(Json(usuario))
}

// DELETE /api/usuarios/{id}  -> soft delete
pub async fn destroy(State(db): State<MySqlPool>, Path(id): Path<u64>) -> Result<impl IntoResponse, AppError> {
    if !Usuario::eliminar(&db, id).await? {
        return Err(no_encontrado());
    }
    Ok(Json(json!({ "message": "Usuario eliminado (soft delete)" })))
}

// PUT /api/usuarios/{id}/restore
pub async fn restore(State(db): State<MySqlPool>, Path(id): Path<u64>) -> Result<impl IntoResponse, AppError> {
    if !Usuario::restaurar(&db, id).await? {
        return Err(AppError::new(StatusCode::NOT_FOUND, "No hay un usuario eliminado con ese id"));
    }
    Ok(Json(json!({ "message": "Usuario restaurado" })))
}

use crate::errors::AppError;
use crate::models::audit::Audit;
use crate::models::token::Token;
use crate::models::usuario::Usuario;
use crate::peticion::InfoPeticion;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::Json;
use serde::Deserialize;
use serde_json::json;
use sqlx::MySqlPool;

fn no_encontrado() -> AppError {
    AppError::new(StatusCode::NOT_FOUND, "Usuario no encontrado")
}

fn invalido(mensaje: &str) -> AppError {
    AppError::new(StatusCode::UNPROCESSABLE_ENTITY, mensaje)
}

#[derive(Deserialize)]
pub struct CrearRequest {
    nombre: String,
    email: String,
    password: String,
}

// Al editar todo es opcional: solo cambia lo que mandes
#[derive(Deserialize)]
pub struct ActualizarRequest {
    nombre: Option<String>,
    email: Option<String>,
    password: Option<String>,
}

// POST /api/usuarios -> crear usuario (estando logueado)
pub async fn store(
    State(db): State<MySqlPool>,
    info: InfoPeticion,
    Json(datos): Json<CrearRequest>,
) -> Result<impl IntoResponse, AppError> {
    if datos.nombre.trim().is_empty() || !datos.email.contains('@') {
        return Err(invalido("Nombre o email inválido"));
    }
    if datos.password.len() < 6 {
        return Err(invalido("La contraseña debe tener al menos 6 caracteres"));
    }
    if Usuario::buscar_por_email(&db, &datos.email).await?.is_some() {
        return Err(invalido("El email ya está registrado"));
    }

    let password_hash = bcrypt::hash(&datos.password, 10)?;
    let id = Usuario::crear(&db, &datos.nombre, &datos.email, &password_hash).await?;

    let nuevos = json!({ "nombre": datos.nombre, "email": datos.email });
    Audit::registrar(&db, &info, "created", "usuarios", id, None, Some(nuevos)).await?;

    Ok((StatusCode::CREATED, Json(json!({ "message": "Usuario creado", "id": id }))))
}

// PUT /api/usuarios/{id} -> editar usuario
pub async fn update(
    State(db): State<MySqlPool>,
    info: InfoPeticion,
    Path(id): Path<u64>,
    Json(datos): Json<ActualizarRequest>,
) -> Result<impl IntoResponse, AppError> {
    let usuario = Usuario::buscar(&db, id).await?.ok_or_else(no_encontrado)?;

    let nombre = datos.nombre.unwrap_or_else(|| usuario.nombre.clone());
    let email = datos.email.unwrap_or_else(|| usuario.email.clone());
    if nombre.trim().is_empty() || !email.contains('@') {
        return Err(invalido("Nombre o email inválido"));
    }
    if email != usuario.email && Usuario::buscar_por_email(&db, &email).await?.is_some() {
        return Err(invalido("El email ya está registrado"));
    }

    // Solo se vuelve a hashear si mandaron una contraseña nueva
    let password = match datos.password.filter(|p| !p.is_empty()) {
        Some(p) if p.len() < 6 => return Err(invalido("La contraseña debe tener al menos 6 caracteres")),
        Some(p) => bcrypt::hash(&p, 10)?,
        None => usuario.password.clone(),
    };

    Usuario::actualizar(&db, id, &nombre, &email, &password).await?;

    let anteriores = json!({ "nombre": usuario.nombre, "email": usuario.email });
    let nuevos = json!({ "nombre": nombre, "email": email });
    Audit::registrar(&db, &info, "updated", "usuarios", id, Some(anteriores), Some(nuevos)).await?;

    Ok(Json(json!({ "message": "Usuario actualizado" })))
}

// GET /api/usuarios
pub async fn index(State(db): State<MySqlPool>) -> Result<impl IntoResponse, AppError> {
    Ok(Json(Usuario::todos(&db).await?))
}

// GET /api/usuarios/eliminados
pub async fn eliminados(State(db): State<MySqlPool>) -> Result<impl IntoResponse, AppError> {
    Ok(Json(Usuario::eliminados(&db).await?))
}

// GET /api/usuarios/{id}
pub async fn show(State(db): State<MySqlPool>, Path(id): Path<u64>) -> Result<impl IntoResponse, AppError> {
    let usuario = Usuario::buscar(&db, id).await?.ok_or_else(no_encontrado)?;
    Ok(Json(usuario))
}

// DELETE /api/usuarios/{id} -> soft delete + cierra todas sus sesiones
pub async fn destroy(
    State(db): State<MySqlPool>,
    info: InfoPeticion,
    Path(id): Path<u64>,
) -> Result<impl IntoResponse, AppError> {
    let usuario = Usuario::buscar(&db, id).await?.ok_or_else(no_encontrado)?;

    Usuario::eliminar(&db, id).await?;
    Token::eliminar_de_usuario(&db, id).await?; // lo bota de todos lados

    Audit::registrar(&db, &info, "deleted", "usuarios", id, Some(json!(usuario)), None).await?;
    Ok(Json(json!({ "message": "Usuario eliminado (soft delete)" })))
}

// PUT /api/usuarios/{id}/restore
pub async fn restore(
    State(db): State<MySqlPool>,
    info: InfoPeticion,
    Path(id): Path<u64>,
) -> Result<impl IntoResponse, AppError> {
    if !Usuario::restaurar(&db, id).await? {
        return Err(AppError::new(StatusCode::NOT_FOUND, "No hay un usuario eliminado con ese id"));
    }
    Audit::registrar(&db, &info, "restored", "usuarios", id, None, None).await?;
    Ok(Json(json!({ "message": "Usuario restaurado" })))
}

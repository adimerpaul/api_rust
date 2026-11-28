use crate::errors::AppError;
use crate::jwt::{self, Claims};
use crate::models::usuario::Usuario;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::{Extension, Json};
use serde::Deserialize;
use serde_json::json;
use sqlx::MySqlPool;

// Datos que llegan en el body (como un FormRequest)
#[derive(Deserialize)]
pub struct RegisterRequest {
    nombre: String,
    email: String,
    password: String,
}

#[derive(Deserialize)]
pub struct LoginRequest {
    email: String,
    password: String,
}

// POST /api/register
pub async fn register(
    State(db): State<MySqlPool>,
    Json(datos): Json<RegisterRequest>,
) -> Result<impl IntoResponse, AppError> {
    // Validaciones simples
    if datos.nombre.trim().is_empty() || !datos.email.contains('@') {
        return Err(AppError::new(StatusCode::UNPROCESSABLE_ENTITY, "Nombre o email inválido"));
    }
    if datos.password.len() < 6 {
        return Err(AppError::new(StatusCode::UNPROCESSABLE_ENTITY, "La contraseña debe tener al menos 6 caracteres"));
    }
    if Usuario::buscar_por_email(&db, &datos.email).await?.is_some() {
        return Err(AppError::new(StatusCode::UNPROCESSABLE_ENTITY, "El email ya está registrado"));
    }

    // Hash::make($password)
    // Cost 10 = igual que NestJS / Laravel antiguo (12 es ~4 veces más lento)
    let password_hash = bcrypt::hash(&datos.password, 10)?;
    let id = Usuario::crear(&db, &datos.nombre, &datos.email, &password_hash).await?;

    Ok((StatusCode::CREATED, Json(json!({ "message": "Usuario creado", "id": id }))))
}

// POST /api/login
pub async fn login(
    State(db): State<MySqlPool>,
    Json(datos): Json<LoginRequest>,
) -> Result<impl IntoResponse, AppError> {
    let error = || AppError::new(StatusCode::UNAUTHORIZED, "Email o contraseña incorrectos");

    // Busca el usuario (que no esté eliminado)
    let usuario = Usuario::buscar_por_email(&db, &datos.email)
        .await?
        .filter(|u| u.deleted_at.is_none())
        .ok_or_else(error)?;

    // Hash::check($password, $usuario->password)
    if !bcrypt::verify(&datos.password, &usuario.password)? {
        return Err(error());
    }

    // Como Hash::needsRehash() de Laravel: si la contraseña se guardó con
    // otro cost (ej. 12), se vuelve a guardar con cost 10.
    // El próximo login de este usuario ya será rápido.
    if !usuario.password.starts_with("$2b$10$") && !usuario.password.starts_with("$2y$10$") {
        let nuevo_hash = bcrypt::hash(&datos.password, 10)?;
        Usuario::actualizar_password(&db, usuario.id, &nuevo_hash).await?;
    }

    let token = jwt::crear_token(usuario.id)?;

    Ok(Json(json!({
        "token": token,
        "token_type": "Bearer",
        "user": usuario
    })))
}

// GET /api/me  -> el usuario dueño del token (auth()->user())
pub async fn me(
    State(db): State<MySqlPool>,
    Extension(claims): Extension<Claims>,
) -> Result<impl IntoResponse, AppError> {
    let usuario = Usuario::buscar(&db, claims.id)
        .await?
        .ok_or_else(|| AppError::new(StatusCode::NOT_FOUND, "Usuario no encontrado"))?;
    Ok(Json(usuario))
}

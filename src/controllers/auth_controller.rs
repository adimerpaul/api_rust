use crate::auth::{self, UsuarioAuth};
use crate::errors::AppError;
use crate::models::audit::Audit;
use crate::models::token::Token;
use crate::models::usuario::Usuario;
use crate::peticion::InfoPeticion;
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
    dispositivo: Option<String>, // opcional: "celular", "insomnia", etc.
}

// POST /api/register
pub async fn register(
    State(db): State<MySqlPool>,
    info: InfoPeticion,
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

    // Cost 10 = igual que NestJS / Laravel antiguo (12 es ~4 veces más lento)
    let password_hash = bcrypt::hash(&datos.password, 10)?;
    let id = Usuario::crear(&db, &datos.nombre, &datos.email, &password_hash).await?;

    // Auditoría
    let nuevos = json!({ "nombre": datos.nombre, "email": datos.email });
    Audit::registrar(&db, &info, "created", "usuarios", id, None, Some(nuevos)).await?;

    Ok((StatusCode::CREATED, Json(json!({ "message": "Usuario creado", "id": id }))))
}

// POST /api/login
pub async fn login(
    State(db): State<MySqlPool>,
    info: InfoPeticion,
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
    if !usuario.password.starts_with("$2b$10$") && !usuario.password.starts_with("$2y$10$") {
        let nuevo_hash = bcrypt::hash(&datos.password, 10)?;
        Usuario::actualizar_password(&db, usuario.id, &nuevo_hash).await?;
    }

    // Crea el token y guarda SU HASH en personal_access_tokens
    let token = auth::generar_token();
    let dispositivo = datos.dispositivo.unwrap_or_else(|| "api".to_string());
    Token::crear(&db, usuario.id, &dispositivo, &auth::hash_token(&token)).await?;

    // Auditoría (el usuario es el que acaba de entrar)
    let info = InfoPeticion { usuario_id: Some(usuario.id), ..info };
    Audit::registrar(&db, &info, "login", "usuarios", usuario.id, None, None).await?;

    Ok(Json(json!({
        "token": token,
        "token_type": "Bearer",
        "user": usuario
    })))
}

// POST /api/logout -> borra el token actual
pub async fn logout(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
    info: InfoPeticion,
) -> Result<impl IntoResponse, AppError> {
    Token::eliminar(&db, yo.token_id, yo.usuario_id).await?;
    Audit::registrar(&db, &info, "logout", "usuarios", yo.usuario_id, None, None).await?;
    Ok(Json(json!({ "message": "Sesión cerrada" })))
}

// GET /api/me -> el usuario dueño del token (auth()->user())
pub async fn me(
    State(db): State<MySqlPool>,
    Extension(yo): Extension<UsuarioAuth>,
) -> Result<impl IntoResponse, AppError> {
    let usuario = Usuario::buscar(&db, yo.usuario_id)
        .await?
        .ok_or_else(|| AppError::new(StatusCode::NOT_FOUND, "Usuario no encontrado"))?;
    Ok(Json(usuario))
}

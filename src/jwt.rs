use crate::errors::AppError;
use axum::extract::Request;
use axum::http::StatusCode;
use axum::middleware::Next;
use axum::response::Response;
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};

// Lo que va guardado dentro del token
#[derive(Serialize, Deserialize, Clone)]
pub struct Claims {
    pub id: u64,    // id del usuario
    pub exp: usize, // fecha de expiración
}

fn secreto() -> String {
    std::env::var("JWT_SECRET").expect("Falta JWT_SECRET en el .env")
}

// Crea un token que dura 24 horas
pub fn crear_token(id: u64) -> Result<String, jsonwebtoken::errors::Error> {
    let exp = (chrono::Utc::now().timestamp() + 60 * 60 * 24) as usize;
    let claims = Claims { id, exp };
    encode(&Header::default(), &claims, &EncodingKey::from_secret(secreto().as_bytes()))
}

// Middleware: como ->middleware('auth') en Laravel
pub async fn auth(mut req: Request, next: Next) -> Result<Response, AppError> {
    let no_autorizado = || AppError::new(StatusCode::UNAUTHORIZED, "Token inválido o ausente");

    // Lee el header "Authorization: Bearer <token>"
    let token = req
        .headers()
        .get("Authorization")
        .and_then(|valor| valor.to_str().ok())
        .and_then(|valor| valor.strip_prefix("Bearer "))
        .ok_or_else(no_autorizado)?;

    let datos = decode::<Claims>(
        token,
        &DecodingKey::from_secret(secreto().as_bytes()),
        &Validation::default(),
    )
    .map_err(|_| no_autorizado())?;

    // Guarda los datos del token para que el controlador los use (como auth()->user())
    req.extensions_mut().insert(datos.claims);
    Ok(next.run(req).await)
}

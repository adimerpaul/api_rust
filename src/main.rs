use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::get,
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

// "Modelo"
#[derive(Clone, Serialize, Deserialize)]
struct Usuario {
    id: u32,
    nombre: String,
    email: String,
}

// Lo que llega en el POST (como un FormRequest)
#[derive(Deserialize)]
struct NuevoUsuario {
    nombre: String,
    email: String,
}

// Estado compartido (por ahora en memoria)
type AppState = Arc<Mutex<Vec<Usuario>>>;

#[tokio::main]
async fn main() {
    let estado: AppState = Arc::new(Mutex::new(Vec::new()));

    // Equivalente a routes/api.php
    let app = Router::new()
        .route("/", get(inicio))
        .route("/usuarios", get(listar).post(crear))
        .route("/usuarios/{id}", get(mostrar).delete(eliminar))
        .with_state(estado);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("Servidor en http://127.0.0.1:3000");
    axum::serve(listener, app).await.unwrap();
}

// "Controladores"
async fn inicio() -> &'static str {
    "API funcionando"
}

async fn listar(State(estado): State<AppState>) -> Json<Vec<Usuario>> {
    Json(estado.lock().unwrap().clone())
}

async fn crear(
    State(estado): State<AppState>,
    Json(datos): Json<NuevoUsuario>,
) -> (StatusCode, Json<Usuario>) {
    let mut lista = estado.lock().unwrap();
    let id = lista.iter().map(|u| u.id).max().unwrap_or(0) + 1;
    let usuario = Usuario { id, nombre: datos.nombre, email: datos.email };
    lista.push(usuario.clone());
    (StatusCode::CREATED, Json(usuario))
}

async fn mostrar(
    State(estado): State<AppState>,
    Path(id): Path<u32>,
) -> Result<Json<Usuario>, StatusCode> {
    estado.lock().unwrap()
        .iter()
        .find(|u| u.id == id)
        .cloned()
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

async fn eliminar(State(estado): State<AppState>, Path(id): Path<u32>) -> StatusCode {
    let mut lista = estado.lock().unwrap();
    let antes = lista.len();
    lista.retain(|u| u.id != id);
    if lista.len() < antes { StatusCode::NO_CONTENT } else { StatusCode::NOT_FOUND }
}
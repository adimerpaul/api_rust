use chrono::NaiveDateTime;
use serde::Serialize;
use sqlx::{FromRow, MySqlPool};

// Modelo Usuario (como app/Models/User.php)
#[derive(Serialize, FromRow)]
pub struct Usuario {
    pub id: u64,
    pub nombre: String,
    pub email: String,
    #[serde(skip_serializing)] // nunca se muestra en el JSON (como $hidden)
    pub password: String,
    pub created_at: NaiveDateTime,
    pub deleted_at: Option<NaiveDateTime>,
}

impl Usuario {
    // Usuario::all()  -> solo los que NO están eliminados
    pub async fn todos(db: &MySqlPool) -> Result<Vec<Usuario>, sqlx::Error> {
        sqlx::query_as("SELECT * FROM usuarios WHERE deleted_at IS NULL")
            .fetch_all(db)
            .await
    }

    // Usuario::onlyTrashed()->get()
    pub async fn eliminados(db: &MySqlPool) -> Result<Vec<Usuario>, sqlx::Error> {
        sqlx::query_as("SELECT * FROM usuarios WHERE deleted_at IS NOT NULL")
            .fetch_all(db)
            .await
    }

    // Usuario::find($id)
    pub async fn buscar(db: &MySqlPool, id: u64) -> Result<Option<Usuario>, sqlx::Error> {
        sqlx::query_as("SELECT * FROM usuarios WHERE id = ? AND deleted_at IS NULL")
            .bind(id)
            .fetch_optional(db)
            .await
    }

    // Usuario::withTrashed()->where('email', $email)->first()
    pub async fn buscar_por_email(db: &MySqlPool, email: &str) -> Result<Option<Usuario>, sqlx::Error> {
        sqlx::query_as("SELECT * FROM usuarios WHERE email = ?")
            .bind(email)
            .fetch_optional(db)
            .await
    }

    // Usuario::create([...]) -> devuelve el id nuevo
    pub async fn crear(db: &MySqlPool, nombre: &str, email: &str, password: &str) -> Result<u64, sqlx::Error> {
        let resultado = sqlx::query("INSERT INTO usuarios (nombre, email, password) VALUES (?, ?, ?)")
            .bind(nombre)
            .bind(email)
            .bind(password)
            .execute(db)
            .await?;
        Ok(resultado.last_insert_id())
    }

    // Cambia la contraseña (ya hasheada) de un usuario
    pub async fn actualizar_password(db: &MySqlPool, id: u64, password: &str) -> Result<(), sqlx::Error> {
        sqlx::query("UPDATE usuarios SET password = ? WHERE id = ?")
            .bind(password)
            .bind(id)
            .execute(db)
            .await?;
        Ok(())
    }

    // $usuario->update([...])
    pub async fn actualizar(db: &MySqlPool, id: u64, nombre: &str, email: &str, password: &str) -> Result<(), sqlx::Error> {
        sqlx::query("UPDATE usuarios SET nombre = ?, email = ?, password = ? WHERE id = ?")
            .bind(nombre)
            .bind(email)
            .bind(password)
            .bind(id)
            .execute(db)
            .await?;
        Ok(())
    }

    // $usuario->delete()  -> SOFT DELETE: solo marca la fecha
    pub async fn eliminar(db: &MySqlPool, id: u64) -> Result<bool, sqlx::Error> {
        let resultado = sqlx::query("UPDATE usuarios SET deleted_at = NOW() WHERE id = ? AND deleted_at IS NULL")
            .bind(id)
            .execute(db)
            .await?;
        Ok(resultado.rows_affected() > 0)
    }

    // $usuario->restore()
    pub async fn restaurar(db: &MySqlPool, id: u64) -> Result<bool, sqlx::Error> {
        let resultado = sqlx::query("UPDATE usuarios SET deleted_at = NULL WHERE id = ? AND deleted_at IS NOT NULL")
            .bind(id)
            .execute(db)
            .await?;
        Ok(resultado.rows_affected() > 0)
    }
}

//! Catálogo informativo de equipamentos de bordo — sem pedidos nem estoque.
use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

use crate::error::{ApiError, ApiResult};
use crate::events;
use crate::extract::{Crew, JsonBody, PathParam};
use crate::state::AppState;
use crate::util::{double_option, limited_text, now_str, nullable_text, required_text};

#[derive(Clone, Serialize)]
pub struct Equipment {
    id: i64,
    name: String,
    description: String,
    photo: Option<String>,
    photo_original: Option<String>,
    created_at: String,
    updated_at: String,
    updated_by: Option<String>,
}

const COLS: &str =
    "id, name, description, photo, photo_original, created_at, updated_at, updated_by";

fn row(r: &rusqlite::Row) -> rusqlite::Result<Equipment> {
    Ok(Equipment {
        id: r.get(0)?,
        name: r.get(1)?,
        description: r.get(2)?,
        photo: r.get(3)?,
        photo_original: r.get(4)?,
        created_at: r.get(5)?,
        updated_at: r.get(6)?,
        updated_by: r.get(7)?,
    })
}

fn get_one(c: &Connection, id: i64) -> ApiResult<Equipment> {
    c.query_row(&format!("SELECT {COLS} FROM equipment WHERE id = ?1"), [id], row)
        .optional()?
        .ok_or_else(|| ApiError::not_found("Equipamento não encontrado"))
}

/// `GET /api/equipment` (todos podem ver).
pub async fn list(State(st): State<AppState>) -> ApiResult<Json<Vec<Equipment>>> {
    let v = st.db.call(|c| {
        let mut s = c.prepare_cached(&format!("SELECT {COLS} FROM equipment ORDER BY name COLLATE NOCASE, id"))?;
        Ok(s.query_map([], row)?.collect::<Result<Vec<_>, _>>()?)
    }).await?;
    Ok(Json(v))
}

#[derive(Deserialize)]
pub struct EquipmentIn {
    name: String,
    description: Option<String>,
    photo: Option<String>,
    photo_original: Option<String>,
}

/// `POST /api/equipment` (tripulação).
pub async fn create(
    State(st): State<AppState>,
    crew: Crew,
    JsonBody(b): JsonBody<EquipmentIn>,
) -> ApiResult<(StatusCode, Json<Equipment>)> {
    let name = required_text(&b.name, "name", 80)?;
    let description = limited_text(b.description.as_deref().unwrap_or(""), "description", 1000)?;
    let photo = nullable_text(b.photo.as_deref(), "photo", 300)?;
    let photo_original = nullable_text(b.photo_original.as_deref(), "photo_original", 300)?;
    let out = st.db.call(move |c| {
        let now = now_str();
        c.execute(
            "INSERT INTO equipment(name,description,photo,photo_original,created_at,updated_at,updated_by)
             VALUES (?1,?2,?3,?4,?5,?5,?6)",
            params![name, description, photo, photo_original, now, crew.name],
        )?;
        get_one(c, c.last_insert_rowid())
    }).await?;
    events::publish_reload(&st, "equipment");
    Ok((StatusCode::CREATED, Json(out)))
}

#[derive(Deserialize)]
pub struct EquipmentPatch {
    name: Option<String>,
    description: Option<String>,
    #[serde(default, deserialize_with = "double_option")]
    photo: Option<Option<String>>,
    #[serde(default, deserialize_with = "double_option")]
    photo_original: Option<Option<String>>,
}

/// `PATCH /api/equipment/:id` (tripulação).
pub async fn update(
    State(st): State<AppState>,
    crew: Crew,
    PathParam(id): PathParam<i64>,
    JsonBody(b): JsonBody<EquipmentPatch>,
) -> ApiResult<Json<Equipment>> {
    let name = b.name.as_deref().map(|v| required_text(v, "name", 80)).transpose()?;
    let description = b.description.as_deref().map(|v| limited_text(v, "description", 1000)).transpose()?;
    let photo = b.photo.map(|v| nullable_text(v.as_deref(), "photo", 300)).transpose()?;
    let photo_original = b.photo_original.map(|v| nullable_text(v.as_deref(), "photo_original", 300)).transpose()?;
    let out = st.db.call(move |c| {
        let old = get_one(c, id)?;
        c.execute(
            "UPDATE equipment SET name = ?1, description = ?2, photo = ?3, photo_original = ?4,
             updated_at = ?5, updated_by = ?6 WHERE id = ?7",
            params![
                name.unwrap_or(old.name),
                description.unwrap_or(old.description),
                photo.unwrap_or(old.photo),
                photo_original.unwrap_or(old.photo_original),
                now_str(),
                crew.name,
                id
            ],
        )?;
        get_one(c, id)
    }).await?;
    events::publish_reload(&st, "equipment");
    Ok(Json(out))
}

/// `DELETE /api/equipment/:id` (tripulação).
pub async fn delete(
    State(st): State<AppState>,
    _crew: Crew,
    PathParam(id): PathParam<i64>,
) -> ApiResult<StatusCode> {
    st.db.call(move |c| {
        if c.execute("DELETE FROM equipment WHERE id = ?1", [id])? == 0 {
            return Err(ApiError::not_found("Equipamento não encontrado"));
        }
        Ok(())
    }).await?;
    events::publish_reload(&st, "equipment");
    Ok(StatusCode::NO_CONTENT)
}

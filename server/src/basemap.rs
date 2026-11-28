//! Proxy restrito de tiles CARTO: a chave fica no ambiente do Unraid, nunca
//! no JS ou na URL vista pelo navegador.
use std::time::Duration;

use axum::extract::State;
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, ETAG, REFERER};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::IntoResponse;

use crate::error::{ApiError, ApiResult};
use crate::extract::PathParam;
use crate::state::AppState;

fn validate(style: &str, z: u8, x: u32, tile: &str) -> ApiResult<u32> {
    if !matches!(style, "voyager" | "dark_all") || z > 20 {
        return Err(ApiError::bad_request("Mapa ou zoom inválido"));
    }
    let y = tile
        .strip_suffix(".png")
        .and_then(|s| s.strip_suffix("@2x").or(Some(s)))
        .and_then(|s| s.parse::<u32>().ok())
        .ok_or_else(|| ApiError::bad_request("Tile inválido"))?;
    let max = 1u32 << z;
    if x >= max || y >= max {
        return Err(ApiError::bad_request("Coordenadas de tile inválidas"));
    }
    Ok(y)
}

/// `GET /api/basemap/{voyager|dark_all}/{z}/{x}/{y}[@2x].png`
pub async fn tile(
    State(st): State<AppState>,
    PathParam((style, z, x, filename)): PathParam<(String, u8, u32, String)>,
    headers: HeaderMap,
) -> ApiResult<impl IntoResponse> {
    let _y = validate(&style, z, x, &filename)?;
    let key = st
        .cfg
        .carto_basemaps_key
        .as_deref()
        .ok_or_else(|| ApiError::unavailable("Configure CARTO_BASEMAPS_API_KEY no Unraid"))?;
    let url = format!("https://basemaps.cartocdn.com/rastertiles/{style}/{z}/{x}/{filename}");
    let mut req = st.http.get(url).query(&[("key", key)]).timeout(Duration::from_secs(15));
    if let Some(referer) = headers.get(REFERER) {
        // A CARTO pode restringir a chave ao domínio do app. Encaminhamos
        // o Referer original sem nunca adicionar a chave aos logs locais.
        req = req.header(REFERER, referer.clone());
    }
    let res = req.send().await.map_err(|_| ApiError::bad_gateway("Mapa CARTO indisponível"))?;
    if !res.status().is_success() {
        return Err(ApiError::new(
            StatusCode::BAD_GATEWAY,
            "CARTO recusou o tile: confira a chave e as restrições de domínio",
        ));
    }
    if res.headers().get(ETAG).and_then(|v| v.to_str().ok()).is_some_and(|v| v.starts_with("\"wm-")) {
        return Err(ApiError::bad_gateway("CARTO exige uma chave válida; confira CARTO_BASEMAPS_API_KEY"));
    }
    let image = res.bytes().await.map_err(|_| ApiError::bad_gateway("Falha ao ler o tile CARTO"))?;
    if image.len() > 2_000_000 || !image.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Err(ApiError::bad_gateway("Resposta CARTO não é um tile PNG"));
    }
    Ok((
        [
            (CONTENT_TYPE, HeaderValue::from_static("image/png")),
            (CACHE_CONTROL, HeaderValue::from_static("public, max-age=86400")),
        ],
        image,
    ))
}

#[cfg(test)]
mod tests {
    use super::validate;

    #[test]
    fn only_known_styles_and_valid_tile_coordinates() {
        assert!(validate("voyager", 12, 1496, "2372.png").is_ok());
        assert!(validate("dark_all", 12, 1496, "2372@2x.png").is_ok());
        assert!(validate("other", 12, 1496, "2372.png").is_err());
        assert!(validate("voyager", 21, 1496, "2372.png").is_err());
        assert!(validate("voyager", 12, 4096, "2372.png").is_err());
        assert!(validate("voyager", 12, 1496, "../2372.png").is_err());
    }
}

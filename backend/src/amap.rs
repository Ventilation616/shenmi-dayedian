use axum::extract::{Query, State};
use serde::Deserialize;

use crate::auth::AppState;
use crate::error::{AppError, AppResult};

/// 高德分享短链解析：
/// 1. 跟随 s.amap.com 短链 302 拿到落地页
/// 2. 从落地页提取 POI ID
/// 3. 调高德「地点详情」API 返回店名/地址/坐标
#[derive(Debug, Deserialize)]
pub struct ResolveQuery {
    pub url: String,
}

#[derive(Debug, Deserialize, serde::Serialize)]
pub struct Poi {
    pub amap_poi_id: String,
    pub name: String,
    pub address: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<(f64, f64)>, // (经度, 纬度)
}

pub async fn resolve(
    State(state): State<AppState>,
    Query(q): Query<ResolveQuery>,
) -> AppResult<axum::Json<Poi>> {
    if state.cfg.amap_key.is_empty() {
        return Err(AppError::BadRequest("服务端未配置 AMAP_KEY，无法解析高德链接".into()));
    }

    // 1. 短链 → 落地页 URL（禁止自动重定向后手动跟随，便于取中间结果）
    let client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let mut current = q.url.trim().to_string();
    let mut poi_id: Option<String> = None;

    for _ in 0..5 {
        let resp = client
            .get(&current)
            .header("user-agent", "Mozilla/5.0")
            .send()
            .await
            .map_err(|e| AppError::BadRequest(format!("短链访问失败: {e}")))?;
        if let Some(loc) = resp.headers().get("location") {
            let next = loc.to_str().unwrap_or_default().to_string();
            if next.contains("pid=") || next.contains("poiid=") {
                poi_id = extract_poi_id(&next);
            }
            current = if next.starts_with("http") { next } else { format!("{}/{}", current.trim_end_matches('/'), next) };
            continue;
        }
        // 落地页 HTML 里也可能带 POI
        if let Ok(body) = resp.text().await {
            if poi_id.is_none() {
                poi_id = extract_poi_id(&body);
            }
        }
        break;
    }

    let poi_id = poi_id.ok_or_else(|| AppError::BadRequest("无法从链接中识别 POI，请手动填写店名".into()))?;

    // 2. 地点详情 API（v3 place detail）
    let detail: serde_json::Value = client
        .get("https://restapi.amap.com/v3/place/detail")
        .query(&[
            ("key", state.cfg.amap_key.as_str()),
            ("id", poi_id.as_str()),
        ])
        .send()
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?
        .json()
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    let poi_json = detail
        .get("pois")
        .and_then(|p| p.get(0))
        .ok_or_else(|| AppError::NotFound("高德未返回该地点详情".into()))?;

    let name = poi_json.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let address = poi_json.get("address").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let location = poi_json
        .get("location")
        .and_then(|v| v.as_str())
        .and_then(parse_location);

    Ok(axum::Json(Poi {
        amap_poi_id: poi_id,
        name,
        address,
        location,
    }))
}

fn extract_poi_id(s: &str) -> Option<String> {
    // 常见形态: pid=B0FFG3XXXX / poiid=B0FFG3XXXX / s.amap.com/detail/B0FFG3XXXX
    for key in ["poiid=", "pid=", "PoiId=", "detail/"] {
        if let Some(idx) = s.find(key) {
            let rest = &s[idx + key.len()..];
            let id: String = rest
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric())
                .collect();
            // 高德 POI ID 以 B 开头，长度 18 左右
            if id.starts_with('B') && id.len() >= 10 {
                return Some(id);
            }
        }
    }
    None
}

fn parse_location(s: &str) -> Option<(f64, f64)> {
    let mut it = s.split(',');
    let lng = it.next()?.trim().parse().ok()?;
    let lat = it.next()?.trim().parse().ok()?;
    Some((lng, lat))
}

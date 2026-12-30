use axum::extract::State;
use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use hmac::{Hmac, Mac};
use sha1::Sha1;

use crate::auth::{AppState, AuthUser};
use crate::error::{AppError, AppResult};

/// 生成阿里云 OSS PUT 直传签名 URL（1 小时有效）
/// 前端拿到 URL 后直接 PUT 文件，不经过后端
pub async fn presign(
    State(state): State<AppState>,
    user: AuthUser,
    axum::Json(req): axum::Json<serde_json::Value>,
) -> AppResult<axum::Json<serde_json::Value>> {
    let _ = user;
    let filename = req
        .get("filename")
        .and_then(|v| v.as_str())
        .ok_or_else(|| AppError::BadRequest("缺少 filename".into()))?;
    let ext = filename
        .rsplit('.')
        .next()
        .filter(|e| !e.is_empty() && e.len() <= 5 && e.chars().all(|c| c.is_ascii_alphanumeric()))
        .unwrap_or("jpg");
    let key = format!("photos/{}/{}.{}", chrono::Utc::now().format("%Y%m%d"), uuid::Uuid::new_v4(), ext);

    let expires = chrono::Utc::now().timestamp() + 3600;
    let secret = state.cfg.oss_access_key_secret.clone();
    let host = format!("{}.{}", state.cfg.oss_bucket, state.cfg.oss_endpoint.trim_start_matches("https://"));
    let resource = format!("/{}/{}", state.cfg.oss_bucket, key);
    let string_to_sign = format!("PUT\n\n\n{}\n{}", expires, resource);

    let mut mac = Hmac::<Sha1>::new_from_slice(secret.as_bytes())
        .map_err(|e| AppError::Internal(e.to_string()))?;
    mac.update(string_to_sign.as_bytes());
    let sig = B64.encode(mac.finalize().into_bytes());

    let url = format!(
        "https://{}/{}?OSSAccessKeyId={}&Expires={}&Signature={}",
        host,
        key,
        urlencode(&state.cfg.oss_access_key_id),
        expires,
        urlencode(&sig)
    );
    Ok(axum::Json(serde_json::json!({ "url": url, "key": key })))
}

fn urlencode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

use axum::extract::{FromRef, FromRequestParts, State};
use axum::http::request::Parts;
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use sqlx::mysql::MySqlPool;

use crate::error::{AppError, AppResult};

const JWT_EXPIRY_DAYS: i64 = 30;

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: u64,
    pub exp: i64,
}

pub fn issue_token(user_id: u64, secret: &str) -> AppResult<String> {
    let claims = Claims {
        sub: user_id,
        exp: (Utc::now() + Duration::days(JWT_EXPIRY_DAYS)).timestamp(),
    };
    encode(&Header::default(), &claims, &EncodingKey::from_secret(secret.as_bytes()))
        .map_err(|e| AppError::Internal(e.to_string()))
}

/// 全局共享状态
#[derive(Clone)]
pub struct AppState {
    pub pool: MySqlPool,
    pub jwt_secret: String,
    pub cfg: crate::config::Config,
}

impl FromRef<AppState> for MySqlPool {
    fn from_ref(s: &AppState) -> MySqlPool {
        s.pool.clone()
    }
}

/// 从 Authorization: Bearer <token> 解出当前用户 id
pub struct AuthUser(pub u64);

impl<S> FromRequestParts<S> for AuthUser
where
    AppState: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> AppResult<Self> {
        let app: AppState = AppState::from_ref(state);
        let token = parts
            .headers
            .get("authorization")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "))
            .ok_or(AppError::Unauthorized)?;
        let data = decode::<Claims>(
            token,
            &DecodingKey::from_secret(app.jwt_secret.as_bytes()),
            &Validation::default(),
        )
        .map_err(|_| AppError::Unauthorized)?;
        Ok(AuthUser(data.claims.sub))
    }
}

#[derive(Debug, Deserialize)]
pub struct RegisterReq {
    pub username: String,
    pub password: String,
    #[serde(default)]
    pub nickname: String,
}

#[derive(Debug, Deserialize)]
pub struct LoginReq {
    pub username: String,
    pub password: String,
}

#[derive(sqlx::FromRow, Serialize)]
pub struct UserRow {
    pub id: u64,
    pub username: String,
    pub nickname: String,
    pub avatar_color: String,
}

pub async fn register(
    State(state): State<AppState>,
    axum::Json(req): axum::Json<RegisterReq>,
) -> AppResult<axum::Json<serde_json::Value>> {
    let username = req.username.trim();
    if username.len() < 3 || req.password.len() < 6 {
        return Err(AppError::BadRequest("用户名至少 3 位，密码至少 6 位".into()));
    }
    let nickname = if req.nickname.trim().is_empty() {
        username.to_string()
    } else {
        req.nickname.trim().to_string()
    };
    let hash = bcrypt::hash(&req.password, 10).map_err(|e| AppError::Internal(e.to_string()))?;

    let result = sqlx::query(
        "INSERT INTO users (username, password_hash, nickname) VALUES (?, ?, ?)",
    )
    .bind(username)
    .bind(&hash)
    .bind(&nickname)
    .execute(&state.pool)
    .await;

    let user_id = match result {
        Ok(r) => r.last_insert_id(),
        Err(sqlx::Error::Database(e)) if e.message().contains("Duplicate") => {
            return Err(AppError::UsernameTaken);
        }
        Err(e) => return Err(e.into()),
    };
    Ok(axum::Json(serde_json::json!({ "user_id": user_id })))
}

pub async fn login(
    State(state): State<AppState>,
    axum::Json(req): axum::Json<LoginReq>,
) -> AppResult<axum::Json<serde_json::Value>> {
    let row: (u64, String) = sqlx::query_as("SELECT id, password_hash FROM users WHERE username = ?")
        .bind(&req.username)
        .fetch_optional(&state.pool)
        .await?
        .ok_or(AppError::BadRequest("用户名或密码错误".into()))?;

    let ok = bcrypt::verify(&req.password, &row.1).map_err(|e| AppError::Internal(e.to_string()))?;
    if !ok {
        return Err(AppError::BadRequest("用户名或密码错误".into()));
    }
    let token = issue_token(row.0, &state.jwt_secret)?;
    let user: UserRow = sqlx::query_as("SELECT id, username, nickname, avatar_color FROM users WHERE id = ?")
        .bind(row.0)
        .fetch_one(&state.pool)
        .await?;
    Ok(axum::Json(serde_json::json!({ "token": token, "user": user })))
}

pub async fn me(
    State(state): State<AppState>,
    user: AuthUser,
) -> AppResult<axum::Json<UserRow>> {
    let user: UserRow = sqlx::query_as("SELECT id, username, nickname, avatar_color FROM users WHERE id = ?")
        .bind(user.0)
        .fetch_one(&state.pool)
        .await?;
    Ok(axum::Json(user))
}

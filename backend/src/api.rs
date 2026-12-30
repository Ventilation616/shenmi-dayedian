use axum::extract::{Path, Query, State};
use serde::{Deserialize, Serialize};
use sqlx::Row;

use crate::auth::{AppState, AuthUser};
use crate::error::{AppError, AppResult};

// ---------- 店单 ----------

#[derive(Serialize, sqlx::FromRow)]
pub struct ListRow {
    pub id: u64,
    pub name: String,
    pub invite_code: String,
    pub owner_id: u64,
    pub member_count: i64,
    pub rest_count: i64,
}

pub async fn my_lists(
    State(state): State<AppState>,
    user: AuthUser,
) -> AppResult<axum::Json<Vec<ListRow>>> {
    let rows: Vec<ListRow> = sqlx::query_as(
        r#"
        SELECT l.id, l.name, l.invite_code, l.owner_id,
               (SELECT COUNT(*) FROM list_members m WHERE m.list_id = l.id) AS member_count,
               (SELECT COUNT(*) FROM restaurants r WHERE r.list_id = l.id) AS rest_count
        FROM store_lists l
        JOIN list_members m ON m.list_id = l.id AND m.user_id = ?
        ORDER BY l.id DESC
        "#,
    )
    .bind(user.0)
    .fetch_all(&state.pool)
    .await?;
    Ok(axum::Json(rows))
}

#[derive(Debug, Deserialize)]
pub struct CreateListReq {
    pub name: String,
}

fn random_code() -> String {
    uuid::Uuid::new_v4().simple().to_string()[..8].to_string()
}

pub async fn create_list(
    State(state): State<AppState>,
    user: AuthUser,
    axum::Json(req): axum::Json<CreateListReq>,
) -> AppResult<axum::Json<serde_json::Value>> {
    let name = req.name.trim();
    if name.is_empty() {
        return Err(AppError::BadRequest("店单名称不能为空".into()));
    }
    let code = random_code();
    let mut tx = state.pool.begin().await?;
    let r = sqlx::query("INSERT INTO store_lists (name, invite_code, owner_id) VALUES (?, ?, ?)")
        .bind(name)
        .bind(&code)
        .bind(user.0)
        .execute(&mut *tx)
        .await?;
    sqlx::query("INSERT INTO list_members (list_id, user_id, role) VALUES (?, ?, 'owner')")
        .bind(r.last_insert_id())
        .bind(user.0)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(axum::Json(serde_json::json!({
        "list_id": r.last_insert_id(),
        "invite_code": code
    })))
}

#[derive(Debug, Deserialize)]
pub struct JoinReq {
    pub invite_code: String,
}

pub async fn join_list(
    State(state): State<AppState>,
    user: AuthUser,
    axum::Json(req): axum::Json<JoinReq>,
) -> AppResult<axum::Json<serde_json::Value>> {
    let list_id: u64 = sqlx::query("SELECT id FROM store_lists WHERE invite_code = ?")
        .bind(&req.invite_code)
        .fetch_optional(&state.pool)
        .await?
        .map(|r| r.get("id"))
        .ok_or_else(|| AppError::NotFound("邀请码无效".into()))?;
    sqlx::query("INSERT IGNORE INTO list_members (list_id, user_id) VALUES (?, ?)")
        .bind(list_id)
        .bind(user.0)
        .execute(&state.pool)
        .await?;
    Ok(axum::Json(serde_json::json!({ "list_id": list_id })))
}

async fn assert_member(state: &AppState, list_id: u64, user_id: u64) -> AppResult<()> {
    let ok: bool = sqlx::query(
        "SELECT COUNT(*) > 0 AS ok FROM list_members WHERE list_id = ? AND user_id = ?",
    )
    .bind(list_id)
    .bind(user_id)
    .fetch_one(&state.pool)
    .await?
    .get("ok");
    if ok {
        Ok(())
    } else {
        Err(AppError::Unauthorized)
    }
}

// ---------- 饭店 ----------

#[derive(Debug, sqlx::FromRow, Serialize)]
pub struct RestCard {
    pub id: u64,
    pub name: String,
    pub address: String,
    pub cuisine: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_per_person: Option<i64>,
    #[sqlx(json)]
    pub tags: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avg_score: Option<f64>,
    pub review_count: i64,
}

#[derive(Debug, Deserialize)]
pub struct ListRestaurantsQuery {
    pub tag: Option<String>,
    pub status: Option<String>, // want = 想吃, visited = 去过了
}

pub async fn list_restaurants(
    State(state): State<AppState>,
    user: AuthUser,
    Path(list_id): Path<u64>,
    Query(q): Query<ListRestaurantsQuery>,
) -> AppResult<axum::Json<Vec<RestCard>>> {
    assert_member(&state, list_id, user.0).await?;

    let mut sql = String::from(
        r#"
        SELECT r.id, r.name, r.address, r.cuisine, r.price_per_person, r.tags,
               AVG(v.taste + v.env + v.service) / 3 AS avg_score,
               COUNT(v.id) AS review_count
        FROM restaurants r
        LEFT JOIN reviews v ON v.restaurant_id = r.id
        WHERE r.list_id = ?
        "#,
    );
    // status 筛选：想吃 = 只有收藏没有评价，去过了 = 有评价
    match q.status.as_deref() {
        Some("visited") => sql.push_str(" AND r.id IN (SELECT restaurant_id FROM reviews)"),
        Some("want") => sql.push_str(" AND r.id NOT IN (SELECT restaurant_id FROM reviews)"),
        _ => {}
    }
    sql.push_str(" GROUP BY r.id");

    let mut rows: Vec<RestCard> = sqlx::query_as::<_, RestCard>(&sql)
        .bind(list_id)
        .fetch_all(&state.pool)
        .await?;

    if let Some(tag) = q.tag.as_deref().filter(|t| !t.is_empty()) {
        rows.retain(|r| r.tags.as_ref().is_some_and(|ts| ts.iter().any(|t| t == tag)));
    }
    Ok(axum::Json(rows))
}

#[derive(Debug, Deserialize)]
pub struct CreateRestReq {
    #[serde(default)]
    pub amap_poi_id: Option<String>,
    pub name: String,
    #[serde(default)]
    pub address: String,
    #[serde(default)]
    pub longitude: Option<f64>,
    #[serde(default)]
    pub latitude: Option<f64>,
    #[serde(default)]
    pub cuisine: String,
    #[serde(default)]
    pub price_per_person: Option<i64>,
    #[serde(default)]
    pub business_hours: String,
    #[serde(default)]
    pub intro: String,
    #[serde(default)]
    pub tags: Vec<String>,
}

pub async fn create_restaurant(
    State(state): State<AppState>,
    user: AuthUser,
    Path(list_id): Path<u64>,
    axum::Json(req): axum::Json<CreateRestReq>,
) -> AppResult<axum::Json<serde_json::Value>> {
    assert_member(&state, list_id, user.0).await?;
    if req.name.trim().is_empty() {
        return Err(AppError::BadRequest("店名不能为空".into()));
    }
    let tags_json = serde_json::to_string(&req.tags).map_err(|e| AppError::Internal(e.to_string()))?;
    // 同一 POI 不重复导入
    let r = sqlx::query(
        r#"
        INSERT INTO restaurants
          (list_id, amap_poi_id, name, address, longitude, latitude,
           cuisine, price_per_person, business_hours, intro, tags, created_by)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(list_id)
    .bind(&req.amap_poi_id)
    .bind(req.name.trim())
    .bind(&req.address)
    .bind(req.longitude)
    .bind(req.latitude)
    .bind(&req.cuisine)
    .bind(req.price_per_person)
    .bind(&req.business_hours)
    .bind(&req.intro)
    .bind(&tags_json)
    .bind(user.0)
    .execute(&state.pool)
    .await;

    let id = match r {
        Ok(r) => r.last_insert_id(),
        Err(sqlx::Error::Database(e)) if e.message().contains("Duplicate") => {
            return Err(AppError::BadRequest("这家店已经在店单里啦".into()));
        }
        Err(e) => return Err(e.into()),
    };
    Ok(axum::Json(serde_json::json!({ "restaurant_id": id })))
}

#[derive(Serialize, sqlx::FromRow)]
pub struct ReviewRow {
    pub id: u64,
    pub user_id: u64,
    pub nickname: String,
    pub avatar_color: String,
    pub taste: f64,
    pub env: f64,
    pub service: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    pub created_at: String,
}

#[derive(Serialize)]
pub struct RestDetail {
    #[serde(flatten)]
    pub base: RestCard,
    pub business_hours: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub intro: Option<String>,
    pub longitude: Option<f64>,
    pub latitude: Option<f64>,
    pub avg_taste: Option<f64>,
    pub avg_env: Option<f64>,
    pub avg_service: Option<f64>,
    pub photos: Vec<String>,
    pub reviews: Vec<ReviewRow>,
}

pub async fn restaurant_detail(
    State(state): State<AppState>,
    user: AuthUser,
    Path(rest_id): Path<u64>,
) -> AppResult<axum::Json<RestDetail>> {
    let base: RestCard = sqlx::query_as(
        r#"
        SELECT r.id, r.name, r.address, r.cuisine, r.price_per_person, r.tags,
               AVG(v.taste + v.env + v.service) / 3 AS avg_score,
               COUNT(v.id) AS review_count
        FROM restaurants r
        LEFT JOIN reviews v ON v.restaurant_id = r.id
        WHERE r.id = ?
        GROUP BY r.id
        "#,
    )
    .bind(rest_id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::NotFound("饭店不存在".into()))?;

    let list_id: u64 = sqlx::query("SELECT list_id FROM restaurants WHERE id = ?")
        .bind(rest_id)
        .fetch_one(&state.pool)
        .await?
        .get("list_id");
    assert_member(&state, list_id, user.0).await?;

    let extra: (Option<String>, Option<String>, Option<f64>, Option<f64>) = sqlx::query_as(
        "SELECT business_hours, intro, longitude, latitude FROM restaurants WHERE id = ?",
    )
    .bind(rest_id)
    .fetch_one(&state.pool)
    .await?;

    let avgs: (Option<f64>, Option<f64>, Option<f64>) = sqlx::query_as(
        "SELECT AVG(taste), AVG(env), AVG(service) FROM reviews WHERE restaurant_id = ?",
    )
    .bind(rest_id)
    .fetch_one(&state.pool)
    .await?;

    let photos: Vec<String> = sqlx::query("SELECT oss_key FROM photos WHERE restaurant_id = ?")
        .bind(rest_id)
        .fetch_all(&state.pool)
        .await?
        .into_iter()
        .map(|r| r.get::<String, _>("oss_key"))
        .collect();

    let reviews: Vec<ReviewRow> = sqlx::query_as(
        r#"
        SELECT v.id, v.user_id, u.nickname, u.avatar_color,
               v.taste, v.env, v.service, v.content,
               DATE_FORMAT(v.created_at, '%Y-%m-%d') AS created_at
        FROM reviews v JOIN users u ON u.id = v.user_id
        WHERE v.restaurant_id = ?
        ORDER BY v.created_at DESC
        "#,
    )
    .bind(rest_id)
    .fetch_all(&state.pool)
    .await?;

    let (business_hours, intro, longitude, latitude) = extra;
    let (avg_taste, avg_env, avg_service) = avgs;
    Ok(axum::Json(RestDetail {
        base,
        business_hours: business_hours.unwrap_or_default(),
        intro,
        longitude,
        latitude,
        avg_taste,
        avg_env,
        avg_service,
        photos,
        reviews,
    }))
}

// ---------- 评价 ----------

#[derive(Debug, Deserialize)]
pub struct ReviewReq {
    pub taste: f64,
    pub env: f64,
    pub service: f64,
    #[serde(default)]
    pub content: String,
}

pub async fn add_review(
    State(state): State<AppState>,
    user: AuthUser,
    Path(rest_id): Path<u64>,
    axum::Json(req): axum::Json<ReviewReq>,
) -> AppResult<axum::Json<serde_json::Value>> {
    for (k, v) in [("taste", req.taste), ("env", req.env), ("service", req.service)] {
        if !(1.0..=5.0).contains(&v) {
            return Err(AppError::BadRequest(format!("{k} 评分需在 1-5 之间")));
        }
    }
    let list_id: u64 = sqlx::query("SELECT list_id FROM restaurants WHERE id = ?")
        .bind(rest_id)
        .fetch_optional(&state.pool)
        .await?
        .map(|r| r.get("list_id"))
        .ok_or_else(|| AppError::NotFound("饭店不存在".into()))?;
    assert_member(&state, list_id, user.0).await?;

    sqlx::query(
        r#"
        INSERT INTO reviews (restaurant_id, user_id, taste, env, service, content)
        VALUES (?, ?, ?, ?, ?, ?)
        ON DUPLICATE KEY UPDATE taste = VALUES(taste), env = VALUES(env),
                                service = VALUES(service), content = VALUES(content),
                                created_at = CURRENT_TIMESTAMP
        "#,
    )
    .bind(rest_id)
    .bind(user.0)
    .bind(req.taste)
    .bind(req.env)
    .bind(req.service)
    .bind(&req.content)
    .execute(&state.pool)
    .await?;
    Ok(axum::Json(serde_json::json!({ "ok": true })))
}

#[derive(Debug, Deserialize)]
pub struct PhotoReq {
    pub key: String,
}

pub async fn add_photo(
    State(state): State<AppState>,
    user: AuthUser,
    Path(rest_id): Path<u64>,
    axum::Json(req): axum::Json<PhotoReq>,
) -> AppResult<axum::Json<serde_json::Value>> {
    let _ = user;
    sqlx::query("INSERT INTO photos (restaurant_id, oss_key, uploaded_by) VALUES (?, ?, ?)")
        .bind(rest_id)
        .bind(&req.key)
        .bind(user.0)
        .execute(&state.pool)
        .await?;
    Ok(axum::Json(serde_json::json!({ "ok": true })))
}

// ---------- 我的 ----------

#[derive(Serialize, sqlx::FromRow)]
pub struct MyStats {
    pub rest_count: i64,
    pub review_count: i64,
}

pub async fn my_stats(
    State(state): State<AppState>,
    user: AuthUser,
) -> AppResult<axum::Json<serde_json::Value>> {
    let s: MyStats = sqlx::query_as(
        r#"
        SELECT
          (SELECT COUNT(*) FROM restaurants r WHERE r.created_by = ?) AS rest_count,
          (SELECT COUNT(*) FROM reviews v WHERE v.user_id = ?) AS review_count
        "#,
    )
    .bind(user.0)
    .bind(user.0)
    .fetch_one(&state.pool)
    .await?;
    Ok(axum::Json(serde_json::json!({
        "rest_count": s.rest_count,
        "review_count": s.review_count
    })))
}

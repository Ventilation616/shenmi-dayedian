use std::env;

#[derive(Clone, Debug)]
pub struct Config {
    pub database_url: String,
    pub jwt_secret: String,
    pub amap_key: String,
    pub oss_access_key_id: String,
    pub oss_access_key_secret: String,
    pub oss_endpoint: String,
    pub oss_bucket: String,
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            database_url: env::var("DATABASE_URL").expect("DATABASE_URL 未设置"),
            jwt_secret: env::var("JWT_SECRET").unwrap_or_else(|_| "dev-secret-change-me".into()),
            amap_key: env::var("AMAP_KEY").unwrap_or_default(),
            oss_access_key_id: env::var("OSS_ACCESS_KEY_ID").unwrap_or_default(),
            oss_access_key_secret: env::var("OSS_ACCESS_KEY_SECRET").unwrap_or_default(),
            oss_endpoint: env::var("OSS_ENDPOINT").unwrap_or_else(|_| "https://oss-cn-hangzhou.aliyuncs.com".into()),
            oss_bucket: env::var("OSS_BUCKET").unwrap_or_default(),
        }
    }
}

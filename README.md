# 寻味 · 饭店收藏 App

和好友一起攒一份私藏店单：高德分享链接一键导入、多用户共创店单、三维评分（味道/环境/服务）、评价。

概念图见 `concept-restaurant-app.html`。

## 技术栈

| 层 | 选型 |
|---|---|
| 前端 | React 18 + TypeScript + Vite + react-router |
| 后端 | Rust (axum + sqlx + JWT) |
| 数据库 | MySQL 8（本地） |
| 照片 | 阿里云 OSS（前端直传，后端签发签名 URL） |
| 登录 | 账号密码（bcrypt + JWT，30 天有效） |
| 地图 | 高德开放平台（短链解析 + POI 详情 + 导航跳转） |

## 目录结构

```
├── backend/            Rust 后端
│   ├── migrations/     MySQL 建表 SQL（sqlx migrate 自动执行）
│   └── src/
│       ├── main.rs     路由与启动
│       ├── auth.rs     注册/登录/鉴权（JWT）
│       ├── api.rs      店单/饭店/评价接口
│       ├── amap.rs     高德短链解析 → POI 详情
│       └── oss.rs      OSS 直传签名
├── frontend/           React 前端
│   └── src/pages/      登录/首页/详情/导入/我的
└── docker-compose.yml  本地一键部署
```

## 本地部署

### 方式一：Docker（推荐）

```bash
# 1. 装好 Docker Desktop 后，在项目根目录：
docker compose up -d

# 2. 打开 http://localhost:5173
```

环境变量（高德 Key、阿里云 AK/SK）写进根目录 `.env` 文件，参考 `backend/.env.example`。

### 方式二：不用 Docker，手动跑

```bash
# 1. 本地装好 MySQL 8，建库：
mysql -u root -p < backend/migrations/001_init.sql

# 2. 跑后端（需要 Rust 1.75+，没有就装：https://rustup.rs）：
cd backend
cp .env.example .env      # 改好 DATABASE_URL 等配置
cargo run                 # 后端在 http://127.0.0.1:8080

# 3. 跑前端（需要 Node 18+）：
cd ../frontend
npm install
npm run dev               # 前端在 http://localhost:5173，已配置代理到后端
```

## 主要接口

| 方法 | 路径 | 说明 |
|---|---|---|
| POST | /api/auth/register | 注册（用户名+密码） |
| POST | /api/auth/login | 登录，返回 JWT |
| GET | /api/auth/me | 当前用户 |
| GET/POST | /api/lists | 我的店单 / 创建店单（自动生成邀请码） |
| POST | /api/lists/join | 凭邀请码加入店单 |
| GET/POST | /api/lists/:id/restaurants | 店单列表（支持 tag/status 筛选）/ 导入饭店 |
| GET | /api/restaurants/:id | 饭店详情（含三维评分聚合、评价、照片） |
| POST | /api/restaurants/:id/reviews | 写/改评价（每人每店一条，可覆盖） |
| GET | /api/amap/resolve?url= | 解析高德分享短链 → POI |
| POST | /api/oss/presign | 生成 OSS 直传签名 URL |
| GET | /api/me/stats | 我的统计 |

## 待办

- [ ] 邀请好友：把邀请码分享出去（当前接口已支持，前端入口待加）
- [ ] 照片上传的前端页面（后端 presign 接口已就绪）
- [ ] 地图页（高德 JS API 展示所有收藏点）
- [ ] 徽章/统计玩法

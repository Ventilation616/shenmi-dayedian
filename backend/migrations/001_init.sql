-- 寻味 · 初始建表
CREATE DATABASE IF NOT EXISTS xunwei DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;
USE xunwei;

CREATE TABLE IF NOT EXISTS users (
  id            BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
  username      VARCHAR(32)  NOT NULL UNIQUE,
  password_hash VARCHAR(100) NOT NULL,
  nickname      VARCHAR(32)  NOT NULL,
  avatar_color  VARCHAR(9)   NOT NULL DEFAULT '#FF5A3C',
  created_at    TIMESTAMP    NOT NULL DEFAULT CURRENT_TIMESTAMP
) ENGINE = InnoDB;

CREATE TABLE IF NOT EXISTS store_lists (
  id          BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
  name        VARCHAR(64) NOT NULL,
  invite_code VARCHAR(10) NOT NULL UNIQUE,
  owner_id    BIGINT UNSIGNED NOT NULL,
  created_at  TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
  CONSTRAINT fk_list_owner FOREIGN KEY (owner_id) REFERENCES users(id)
) ENGINE = InnoDB;

CREATE TABLE IF NOT EXISTS list_members (
  list_id   BIGINT UNSIGNED NOT NULL,
  user_id   BIGINT UNSIGNED NOT NULL,
  role      ENUM('owner','member') NOT NULL DEFAULT 'member',
  joined_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
  PRIMARY KEY (list_id, user_id),
  CONSTRAINT fk_member_list FOREIGN KEY (list_id) REFERENCES store_lists(id) ON DELETE CASCADE,
  CONSTRAINT fk_member_user FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
) ENGINE = InnoDB;

CREATE TABLE IF NOT EXISTS restaurants (
  id                BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
  list_id           BIGINT UNSIGNED NOT NULL,
  amap_poi_id       VARCHAR(64) NULL UNIQUE,
  name              VARCHAR(128) NOT NULL,
  address           VARCHAR(255) NOT NULL DEFAULT '',
  longitude         DECIMAL(10,6) NULL,
  latitude          DECIMAL(10,6) NULL,
  cuisine           VARCHAR(32)  NOT NULL DEFAULT '',
  price_per_person  INT NULL COMMENT '人均(元)',
  business_hours    VARCHAR(64)  NOT NULL DEFAULT '',
  intro             TEXT NULL,
  tags              JSON NULL COMMENT '["想吃","夜宵"]',
  created_by        BIGINT UNSIGNED NOT NULL,
  created_at        TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
  CONSTRAINT fk_rest_list  FOREIGN KEY (list_id) REFERENCES store_lists(id) ON DELETE CASCADE,
  CONSTRAINT fk_rest_owner FOREIGN KEY (created_by) REFERENCES users(id),
  INDEX idx_rest_list (list_id)
) ENGINE = InnoDB;

CREATE TABLE IF NOT EXISTS reviews (
  id            BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
  restaurant_id BIGINT UNSIGNED NOT NULL,
  user_id       BIGINT UNSIGNED NOT NULL,
  taste         DECIMAL(2,1) NOT NULL,
  env           DECIMAL(2,1) NOT NULL,
  service       DECIMAL(2,1) NOT NULL,
  content       TEXT,
  created_at    TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
  UNIQUE KEY uk_review_once (restaurant_id, user_id),
  CONSTRAINT fk_review_rest FOREIGN KEY (restaurant_id) REFERENCES restaurants(id) ON DELETE CASCADE,
  CONSTRAINT fk_review_user FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
) ENGINE = InnoDB;

CREATE TABLE IF NOT EXISTS photos (
  id            BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
  restaurant_id BIGINT UNSIGNED NOT NULL,
  oss_key       VARCHAR(255) NOT NULL,
  uploaded_by   BIGINT UNSIGNED NOT NULL,
  created_at    TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
  CONSTRAINT fk_photo_rest FOREIGN KEY (restaurant_id) REFERENCES restaurants(id) ON DELETE CASCADE,
  INDEX idx_photo_rest (restaurant_id)
) ENGINE = InnoDB;

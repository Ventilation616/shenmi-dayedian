const TOKEN_KEY = 'xunwei_token';

export function getToken(): string | null {
  return localStorage.getItem(TOKEN_KEY);
}

export function setToken(token: string) {
  localStorage.setItem(TOKEN_KEY, token);
}

export function clearToken() {
  localStorage.removeItem(TOKEN_KEY);
}

export class ApiError extends Error {}

async function request<T>(path: string, options: RequestInit = {}): Promise<T> {
  const headers: Record<string, string> = {
    'Content-Type': 'application/json',
    ...(options.headers as Record<string, string>),
  };
  const token = getToken();
  if (token) headers.Authorization = `Bearer ${token}`;

  const resp = await fetch(path, { ...options, headers });
  const body = await resp.json().catch(() => ({}));
  if (!resp.ok) {
    if (resp.status === 401) clearToken();
    throw new ApiError(body.error || `请求失败 (${resp.status})`);
  }
  return body as T;
}

export const api = {
  get: <T>(path: string) => request<T>(path),
  post: <T>(path: string, data?: unknown) =>
    request<T>(path, { method: 'POST', body: JSON.stringify(data ?? {}) }),
};

// ---------- 类型 ----------

export interface User {
  id: number;
  username: string;
  nickname: string;
  avatar_color: string;
}

export interface ListInfo {
  id: number;
  name: string;
  invite_code: string;
  owner_id: number;
  member_count: number;
  rest_count: number;
}

export interface RestCard {
  id: number;
  name: string;
  address: string;
  cuisine: string;
  price_per_person?: number;
  tags?: string[];
  avg_score?: number;
  review_count: number;
}

export interface Review {
  id: number;
  user_id: number;
  nickname: string;
  avatar_color: string;
  taste: number;
  env: number;
  service: number;
  content?: string;
  created_at: string;
}

export interface RestDetail extends RestCard {
  business_hours: string;
  intro?: string;
  longitude?: number;
  latitude?: number;
  avg_taste?: number;
  avg_env?: number;
  avg_service?: number;
  photos: string[];
  reviews: Review[];
}

export interface Poi {
  amap_poi_id: string;
  name: string;
  address: string;
  location?: [number, number];
}

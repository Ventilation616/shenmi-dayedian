import { useEffect, useState } from 'react';
import { useNavigate } from 'react-router-dom';
import { api, User } from '../api';
import TabBar from '../components/TabBar';

interface Stats {
  rest_count: number;
  review_count: number;
}

export default function Profile() {
  const nav = useNavigate();
  const [user, setUser] = useState<User | null>(null);
  const [stats, setStats] = useState<Stats | null>(null);

  useEffect(() => {
    api.get<User>('/api/auth/me').then(setUser).catch(() => nav('/login'));
    api.get<Stats>('/api/me/stats').then(setStats).catch(() => {});
  }, [nav]);

  function logout() {
    localStorage.removeItem('xunwei_token');
    nav('/login');
  }

  return (
    <div className="screen">
      <div className="page">
        <div className="me-head">
          <div className="me-avatar">{user ? user.nickname.slice(0, 1) : '主'}</div>
          <div>
            <div style={{ fontSize: 19, fontWeight: 700 }}>{user?.nickname ?? '…'}</div>
            <div className="subtitle">@{user?.username}</div>
          </div>
        </div>

        <div className="stat-row">
          <div className="stat"><div className="n">{stats?.rest_count ?? '-'}</div><div className="k">导入</div></div>
          <div className="stat"><div className="n">{stats?.review_count ?? '-'}</div><div className="k">评价</div></div>
        </div>

        <div className="section-t">账号</div>
        <button className="btn-outline" onClick={logout} style={{ borderRadius: 'var(--r-md)' }}>
          退出登录
        </button>

        <div style={{ fontSize: 11, color: 'var(--text2)', marginTop: 24, textAlign: 'center', lineHeight: 1.7 }}>
          寻味 · 和好友一起攒一份私藏店单
        </div>
      </div>
      <TabBar />
    </div>
  );
}

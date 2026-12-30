import { useState } from 'react';
import { useNavigate } from 'react-router-dom';
import { api, setToken } from '../api';

export default function Login() {
  const nav = useNavigate();
  const [mode, setMode] = useState<'login' | 'register'>('login');
  const [username, setUsername] = useState('');
  const [password, setPassword] = useState('');
  const [nickname, setNickname] = useState('');
  const [loading, setLoading] = useState(false);
  const [err, setErr] = useState('');

  async function submit() {
    if (!username.trim() || !password) {
      setErr('请填写用户名和密码');
      return;
    }
    setLoading(true);
    setErr('');
    try {
      if (mode === 'register') {
        await api.post('/api/auth/register', { username, password, nickname });
      }
      const r = await api.post<{ token: string }>('/api/auth/login', { username, password });
      setToken(r.token);
      nav('/');
    } catch (e) {
      setErr(e instanceof Error ? e.message : '出错了');
    } finally {
      setLoading(false);
    }
  }

  return (
    <div className="phone-frame">
      <div className="screen">
        <div className="page" style={{ paddingTop: 96 }}>
          <div style={{ fontSize: 44, textAlign: 'center' }}>🍜</div>
          <div className="title" style={{ textAlign: 'center', marginTop: 16 }}>寻味</div>
          <div className="subtitle" style={{ textAlign: 'center' }}>和好友一起攒一份私藏店单</div>

          <div style={{ marginTop: 40 }}>
            <div className="field">
              <input
                placeholder="用户名"
                value={username}
                onChange={(e) => setUsername(e.target.value)}
              />
            </div>
            {mode === 'register' && (
              <div className="field">
                <input
                  placeholder="昵称（可选）"
                  value={nickname}
                  onChange={(e) => setNickname(e.target.value)}
                />
              </div>
            )}
            <div className="field">
              <input
                type="password"
                placeholder="密码"
                value={password}
                onChange={(e) => setPassword(e.target.value)}
                onKeyDown={(e) => e.key === 'Enter' && submit()}
              />
            </div>

            {err && <div style={{ color: 'var(--primary)', fontSize: 13, marginBottom: 12 }}>{err}</div>}

            <button className="btn-primary" onClick={submit} disabled={loading}>
              {loading ? '请稍候…' : mode === 'login' ? '登录' : '注册并登录'}
            </button>
            <button
              className="btn-outline"
              style={{ marginTop: 12 }}
              onClick={() => { setMode(mode === 'login' ? 'register' : 'login'); setErr(''); }}
            >
              {mode === 'login' ? '没有账号？去注册' : '已有账号？去登录'}
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}

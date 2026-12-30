import { useEffect, useState } from 'react';
import { useNavigate, useParams } from 'react-router-dom';
import { api, RestDetail } from '../api';

function scoreOf(r: { avg_score?: number; avg_taste?: number; avg_env?: number; avg_service?: number }) {
  if (r.avg_score != null) return r.avg_score;
  const parts = [r.avg_taste, r.avg_env, r.avg_service].filter((v) => v != null) as number[];
  if (parts.length === 0) return 0;
  return parts.reduce((a, b) => a + b, 0) / parts.length;
}

export default function Detail() {
  const { id } = useParams();
  const nav = useNavigate();
  const [detail, setDetail] = useState<RestDetail | null>(null);
  const [err, setErr] = useState('');

  useEffect(() => {
    api
      .get<RestDetail>(`/api/restaurants/${id}`)
      .then(setDetail)
      .catch((e) => setErr(e instanceof Error ? e.message : '加载失败'));
  }, [id]);

  if (err) return <div className="phone-frame"><div className="empty">{err}</div></div>;
  if (!detail) return <div className="phone-frame"><div className="empty">加载中…</div></div>;

  const amapUrl =
    detail.longitude && detail.latitude
      ? `https://uri.amap.com/marker?position=${detail.longitude},${detail.latitude}&name=${encodeURIComponent(detail.name)}`
      : `https://ditu.amap.com/search?query=${encodeURIComponent(detail.name)}`;

  return (
    <div className="phone-frame">
      <div className="screen">
        <div className="hero">🍲</div>
        <div className="backbtn" onClick={() => nav(-1)}>←</div>
        <div className="detail-body">
          <div className="dname">{detail.name}</div>
          <div className="dsub">
            <span className="dscore">{scoreOf(detail).toFixed(1)}</span>
            {detail.price_per_person != null && <span>¥{detail.price_per_person}/人</span>}
            {detail.cuisine && <span>{detail.cuisine}</span>}
            {detail.business_hours && <span className="dstatus">营业中 {detail.business_hours}</span>}
          </div>

          {(detail.avg_taste != null || detail.avg_env != null || detail.avg_service != null) && (
            <div className="rate-break">
              <div className="rb"><div className="k">味道</div><div className="v">{(detail.avg_taste ?? 0).toFixed(1)} <small style={{ fontSize: 10, color: 'var(--text2)', fontWeight: 400 }}>/5</small></div></div>
              <div className="rb"><div className="k">环境</div><div className="v">{(detail.avg_env ?? 0).toFixed(1)} <small style={{ fontSize: 10, color: 'var(--text2)', fontWeight: 400 }}>/5</small></div></div>
              <div className="rb"><div className="k">服务</div><div className="v">{(detail.avg_service ?? 0).toFixed(1)} <small style={{ fontSize: 10, color: 'var(--text2)', fontWeight: 400 }}>/5</small></div></div>
            </div>
          )}

          <a
            href={amapUrl}
            target="_blank"
            rel="noreferrer"
            className="btn-outline"
            style={{
              display: 'flex', alignItems: 'center', justifyContent: 'center',
              marginTop: 12, textDecoration: 'none', color: '#fff',
              background: 'var(--blue)', borderColor: 'var(--blue)', height: 40, borderRadius: 20,
            }}
          >
            🧭 高德导航
          </a>
          <div style={{ fontSize: 12, color: 'var(--text2)', marginTop: 8 }}>{detail.address}</div>

          {detail.intro && (
            <>
              <div className="section-t">简介</div>
              <div style={{ fontSize: 13, color: 'var(--text2)', lineHeight: 1.7 }}>{detail.intro}</div>
            </>
          )}

          <div className="section-t">评价 · {detail.reviews.length} 条</div>
          {detail.reviews.map((rv) => (
            <div key={rv.id} className="review">
              <div className="rv-head">
                <div className="avatar" style={{ background: rv.avatar_color }}>
                  {rv.nickname.slice(0, 1)}
                </div>
                <div className="rv-name">{rv.nickname}</div>
                <div className="rv-stars">
                  味 {rv.taste} · 环 {rv.env} · 服 {rv.service}
                </div>
              </div>
              {rv.content && <div className="rv-text">{rv.content}</div>}
              <div className="rv-meta"><span>{rv.created_at}</span></div>
            </div>
          ))}
          {detail.reviews.length === 0 && (
            <div className="empty">还没有评价，去吃一顿来打分吧</div>
          )}
        </div>

        <div
          style={{
            position: 'fixed', bottom: 0, left: '50%', transform: 'translateX(-50%)',
            width: '100%', maxWidth: 430, height: 80, background: 'var(--card)',
            borderTop: '1px solid var(--line)', display: 'flex', alignItems: 'center',
            padding: '0 20px', zIndex: 10,
          }}
        >
          <button
            className="btn-primary"
            style={{ flex: 1 }}
            onClick={() => nav(`/add?review=${detail.id}`)}
          >
            ⭐ 写评价
          </button>
        </div>
      </div>
    </div>
  );
}

import { useEffect, useState } from 'react';
import { useNavigate, useSearchParams } from 'react-router-dom';
import { api, getToken, Poi } from '../api';

const DEFAULT_TAGS = ['想吃', '去过了', '夜宵', '朋友聚餐', '性价比', '约会'];

export default function Add() {
  const nav = useNavigate();
  const [params] = useSearchParams();
  const reviewRestId = params.get('review');

  const [mode, setMode] = useState<'import' | 'review'>(reviewRestId ? 'review' : 'import');

  // 导入表单
  const [link, setLink] = useState('');
  const [poi, setPoi] = useState<Poi | null>(null);
  const [manualName, setManualName] = useState('');
  const [manualAddr, setManualAddr] = useState('');
  const [cuisine, setCuisine] = useState('');
  const [tags, setTags] = useState<string[]>(['想吃']);
  const [note, setNote] = useState('');

  // 评价表单
  const [taste, setTaste] = useState(4);
  const [env, setEnv] = useState(4);
  const [service, setService] = useState(4);
  const [content, setContent] = useState('');

  const [loading, setLoading] = useState(false);
  const [err, setErr] = useState('');
  const [ok, setOk] = useState('');

  useEffect(() => {
    setMode(reviewRestId ? 'review' : 'import');
  }, [reviewRestId]);

  async function resolveLink() {
    setErr('');
    setPoi(null);
    if (!link.trim()) return;
    setLoading(true);
    try {
      const p = await api.get<Poi>(`/api/amap/resolve?url=${encodeURIComponent(link.trim())}`);
      setPoi(p);
    } catch (e) {
      setErr(e instanceof Error ? e.message : '识别失败');
    } finally {
      setLoading(false);
    }
  }

  async function saveImport() {
    setErr('');
    setLoading(true);
    try {
      await api.post('/api/lists/1/restaurants', {
        amap_poi_id: poi?.amap_poi_id,
        name: poi?.name ?? manualName,
        address: poi?.address ?? manualAddr,
        longitude: poi?.location?.[0],
        latitude: poi?.location?.[1],
        cuisine,
        intro: note,
        tags,
      });
      setOk('导入成功');
      setTimeout(() => nav('/'), 800);
    } catch (e) {
      setErr(e instanceof Error ? e.message : '保存失败');
    } finally {
      setLoading(false);
    }
  }

  async function saveReview() {
    setErr('');
    setLoading(true);
    try {
      await api.post(`/api/restaurants/${reviewRestId}/reviews`, {
        taste, env, service, content,
      });
      setOk('评价成功');
      setTimeout(() => nav(`/restaurant/${reviewRestId}`), 800);
    } catch (e) {
      setErr(e instanceof Error ? e.message : '保存失败');
    } finally {
      setLoading(false);
    }
  }

  function toggleTag(t: string) {
    setTags((ts) => (ts.includes(t) ? ts.filter((x) => x !== t) : [...ts, t]));
  }

  return (
    <div className="phone-frame">
      <div className="screen">
        <div className="page" style={{ paddingBottom: 40 }}>
          <div style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
            <span style={{ cursor: 'pointer', fontSize: 20 }} onClick={() => nav(-1)}>←</span>
            <div style={{ fontSize: 18, fontWeight: 700 }}>
              {mode === 'import' ? '导入饭店' : '写评价'}
            </div>
          </div>

          {mode === 'import' ? (
            <>
              <div className="link-box">
                <div className="link-badge">高德分享链接</div>
                <input
                  placeholder="粘贴高德地图分享链接（如 https://s.amap.com/xxxx）"
                  value={link}
                  onChange={(e) => setLink(e.target.value)}
                  style={{
                    border: 'none', outline: 'none', background: 'transparent',
                    fontSize: 13, width: '100%', color: 'var(--text)',
                  }}
                />
                <button
                  onClick={resolveLink}
                  disabled={loading}
                  style={{
                    marginTop: 10, height: 34, borderRadius: 17, border: 'none',
                    background: 'var(--primary)', color: '#fff', fontSize: 13,
                    padding: '0 18px', cursor: 'pointer',
                  }}
                >
                  识别
                </button>
              </div>

              {poi && (
                <div className="poi-result">
                  <div>
                    <div className="poi-name">{poi.name}</div>
                    <div className="poi-addr">{poi.address}</div>
                  </div>
                  <div className="poi-ok">已识别 ✓</div>
                </div>
              )}

              <div className="section-t">或手动填写</div>
              <div className="field">
                <input placeholder="店名" value={poi ? '' : manualName} onChange={(e) => setManualName(e.target.value)} />
              </div>
              <div className="field">
                <input placeholder="地址" value={poi ? '' : manualAddr} onChange={(e) => setManualAddr(e.target.value)} />
              </div>
              <div className="field">
                <input placeholder="菜系（川菜 / 日料 / 夜宵…）" value={cuisine} onChange={(e) => setCuisine(e.target.value)} />
              </div>

              <div className="section-t">标签</div>
              <div className="tag-grid">
                {DEFAULT_TAGS.map((t) => (
                  <div key={t} className={`pick ${tags.includes(t) ? 'on' : ''}`} onClick={() => toggleTag(t)}>
                    {t}
                  </div>
                ))}
              </div>

              <div className="section-t">备注</div>
              <div className="field" style={{ height: 'auto', padding: '12px 16px' }}>
                <textarea
                  rows={3}
                  placeholder="想写就写，比如：周五晚 6 点后人多，记得提前取号…"
                  value={note}
                  onChange={(e) => setNote(e.target.value)}
                />
              </div>

              {err && <div style={{ color: 'var(--primary)', fontSize: 13, margin: '8px 0' }}>{err}</div>}
              {ok && <div style={{ color: 'var(--green)', fontSize: 13, margin: '8px 0' }}>{ok}</div>}
              <button className="btn-primary" onClick={saveImport} disabled={loading}>
                {loading ? '保存中…' : '导入到店单'}
              </button>
            </>
          ) : (
            <>
              <div className="score-row" style={{ marginTop: 16 }}>
                {(
                  [
                    ['味道', taste, setTaste],
                    ['环境', env, setEnv],
                    ['服务', service, setService],
                  ] as const
                ).map(([k, val, set]) => (
                  <div className="score-line" key={k}>
                    <span className="k">{k}</span>
                    <input
                      type="range"
                      min={1}
                      max={5}
                      step={0.5}
                      value={val}
                      onChange={(e) => set(Number(e.target.value))}
                    />
                    <span className="num">{val}</span>
                  </div>
                ))}
              </div>

              <div className="section-t">评价内容</div>
              <div className="field" style={{ height: 'auto', padding: '12px 16px' }}>
                <textarea
                  rows={4}
                  placeholder="这家店怎么样？有什么必点菜…"
                  value={content}
                  onChange={(e) => setContent(e.target.value)}
                />
              </div>

              {err && <div style={{ color: 'var(--primary)', fontSize: 13, margin: '8px 0' }}>{err}</div>}
              {ok && <div style={{ color: 'var(--green)', fontSize: 13, margin: '8px 0' }}>{ok}</div>}
              <button className="btn-primary" onClick={saveReview} disabled={loading}>
                {loading ? '保存中…' : '发布评价'}
              </button>
            </>
          )}
        </div>
      </div>
    </div>
  );
}

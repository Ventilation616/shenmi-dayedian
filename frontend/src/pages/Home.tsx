import { useCallback, useEffect, useState } from 'react';
import { useNavigate } from 'react-router-dom';
import { api, RestCard as RestCardType } from '../api';
import TabBar from '../components/TabBar';

const GRADS = ['g1', 'g2', 'g3'];
const EMOJIS = ['🍲', '🍣', '🥘', '🍜', '🦞', '🍺', '🍲', '🥟'];

function Stars({ score }: { score: number }) {
  const full = Math.round(score);
  return (
    <span className="stars-svg" title={`${score}`}>
      {[1, 2, 3, 4, 5].map((i) => (
        <svg
          key={i}
          width="13"
          height="13"
          viewBox="0 0 24 24"
          fill="var(--star)"
          style={{ opacity: i <= full ? 1 : 0.3 }}
        >
          <path d="M12 2l3 6.6 7 .8-5.2 4.8 1.4 7L12 17.7 5.8 21.2l1.4-7L2 9.4l7-.8z" />
        </svg>
      ))}
    </span>
  );
}

export default function Home() {
  const nav = useNavigate();
  const [list, setList] = useState<RestCardType[]>([]);
  const [filter, setFilter] = useState<'all' | 'want' | 'visited'>('all');
  const [keyword, setKeyword] = useState('');
  const [loading, setLoading] = useState(true);
  const [err, setErr] = useState('');

  useEffect(() => {
    api
      .get<RestCardType[]>('/api/lists/1/restaurants')
      .then(setList)
      .catch((e) => setErr(e instanceof Error ? e.message : '加载失败'))
      .finally(() => setLoading(false));
  }, []);

  const shown = useCallback(() => {
    let arr = list;
    if (filter === 'want') arr = arr.filter((r) => r.review_count === 0);
    if (filter === 'visited') arr = arr.filter((r) => r.review_count > 0);
    if (keyword.trim()) {
      const k = keyword.trim().toLowerCase();
      arr = arr.filter(
        (r) =>
          r.name.toLowerCase().includes(k) ||
          r.address.toLowerCase().includes(k) ||
          r.cuisine.toLowerCase().includes(k),
      );
    }
    return arr;
  }, [list, filter, keyword]);

  return (
    <div className="screen">
      <div className="page">
        <div className="title">寻味</div>
        <div className="subtitle">共同维护的店单</div>
        <div className="searchbar">
          🔍
          <input
            placeholder="搜索店名 / 菜系 / 地址"
            value={keyword}
            onChange={(e) => setKeyword(e.target.value)}
          />
        </div>
        <div className="chips">
          <div className={`chip ${filter === 'all' ? 'on' : ''}`} onClick={() => setFilter('all')}>
            全部 {list.length}
          </div>
          <div className={`chip hot ${filter === 'want' ? 'on' : ''}`} onClick={() => setFilter('want')}>
            🔥 想吃
          </div>
          <div className={`chip ${filter === 'visited' ? 'on' : ''}`} onClick={() => setFilter('visited')}>
            去过了
          </div>
        </div>

        <div style={{ marginTop: 14 }}>
          {loading && <div className="empty">加载中…</div>}
          {err && <div className="empty">{err}</div>}
          {!loading && !err && shown().length === 0 && (
            <div className="empty">
              还没有收藏的店
              <br />
              点下面的 ＋ 用高德链接导入吧
            </div>
          )}
          {shown().map((r, i) => (
            <div key={r.id} className="rest-card" onClick={() => nav(`/restaurant/${r.id}`)}>
              <div className={`rest-img ${GRADS[i % 3]}`}>{EMOJIS[i % EMOJIS.length]}</div>
              <div className="rest-body">
                <div className="rest-name-row">
                  <div className="rest-name">{r.name}</div>
                  {r.review_count === 0 && <div className="wanna">想吃</div>}
                </div>
                <div className="stars-row">
                  {r.avg_score != null && (
                    <>
                      <Stars score={r.avg_score} />
                      <span className="score">{r.avg_score.toFixed(1)}</span>
                    </>
                  )}
                  {r.price_per_person != null && (
                    <span className="price">¥{r.price_per_person}/人</span>
                  )}
                </div>
                <div className="rest-tags">
                  {r.cuisine && <span className="ttag">{r.cuisine}</span>}
                  {(r.tags ?? []).slice(0, 3).map((t) => (
                    <span key={t} className="ttag">{t}</span>
                  ))}
                </div>
                <div className="rest-addr">{r.address}</div>
              </div>
            </div>
          ))}
        </div>
      </div>
      <TabBar />
    </div>
  );
}

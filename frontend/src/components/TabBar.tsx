import { NavLink, useNavigate } from 'react-router-dom';

export default function TabBar({ add }: { add?: () => void }) {
  const nav = useNavigate();
  const tab = (path: string, label: string, icon: string) => (
    <NavLink
      to={path}
      className={({ isActive }) => `tab ${isActive ? 'on' : ''}`}
      style={{ background: 'none', border: 'none' }}
    >
      <span style={{ fontSize: 20 }}>{icon}</span>
      {label}
    </NavLink>
  );

  return (
    <div className="tabbar">
      {tab('/', '首页', '🏠')}
      {tab('/profile', '我的', '👤')}
      <div
        className="tab"
        onClick={() => (add ? add() : nav('/add'))}
        style={{ cursor: 'pointer' }}
      >
        <div className="tab-add">＋</div>
      </div>
      <div className="tab" style={{ opacity: 0.5 }}>
        <span style={{ fontSize: 20 }}>🗺</span>
        地图
      </div>
    </div>
  );
}

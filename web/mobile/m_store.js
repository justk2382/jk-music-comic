/* Thuộc: MOBILE. Làm: lưu theo dõi và lịch sử đọc trong máy (localStorage), xuất / nhập JSON để sao lưu. Từ 3.2.2 gộp lịch sử từ kho dùng chung (mergeHist, đồng bộ ở m_sync.js). Không làm: gọi mạng (m_api.js), vẽ giao diện (m_app.js). */
window.JKM = window.JKM || {};
(function (M) {
  const g = (k, d) => { try { const v = JSON.parse(localStorage.getItem('jkm_' + k)); return v == null ? d : v; } catch (e) { return d; } };
  const s = (k, v) => { try { localStorage.setItem('jkm_' + k, JSON.stringify(v)); } catch (e) {} };
  M.store = {
    fav: () => g('fav', []),
    hist: () => g('hist', {}),
    isFav: id => g('fav', []).some(x => x.id === id),
    toggleFav(it) { let f = g('fav', []); if (f.some(x => x.id === it.id)) f = f.filter(x => x.id !== it.id); else f.unshift({ id: it.id, title: it.title, cover: it.cover }); s('fav', f); return f.some(x => x.id === it.id); },
    markRead(it, num) {
      const h = g('hist', {}); const e = h[it.id] || { read: [] };
      e.id = it.id; e.title = it.title || e.title; e.cover = it.cover || e.cover; e.num = String(num); e.ts = Date.now();
      e.read = (e.read || []).filter(n => n !== String(num)); e.read.push(String(num)); if (e.read.length > 1500) e.read = e.read.slice(-1500);
      h[it.id] = e; s('hist', h);
    },
    recent: () => Object.values(g('hist', {})).sort((a, b) => (b.ts || 0) - (a.ts || 0)),
    clearHist: () => { s('hist', {}); s('clr', Date.now()); },
    syncBody: () => ({ hist: Object.fromEntries(Object.entries(g('hist', {})).map(([k, e]) => [k, { id: e.id, title: e.title, cover: e.cover, src: 'goctruyentranh', num: e.num, ts: e.ts, rn: e.read || [] }])), clr: g('clr', 0) }),
    mergeHist(r, clr) {      // 3.2.2: gộp lịch sử từ kho dùng chung; trả true nếu có đổi
      const h = g('hist', {}); let ch = false; if (clr > g('clr', 0)) s('clr', clr);
      for (const k of Object.keys(h)) if (clr && (h[k].ts || 0) <= clr) { delete h[k]; ch = true; }
      for (const [id, o] of Object.entries(r || {})) {
        const rd = (o.rn || []).map(String), e = h[id];
        if (!e) { h[id] = { id, title: o.title, cover: o.cover, num: String(o.num || ''), ts: o.ts, read: rd.slice(-1500) }; ch = true; continue; }
        const have = new Set(e.read || []), add = rd.filter(n => !have.has(n)); if (add.length) { e.read = (e.read || []).concat(add).slice(-1500); ch = true; }
        if ((o.ts || 0) > (e.ts || 0) && o.num) { e.num = String(o.num); e.ts = o.ts; if (o.title) e.title = o.title; if (o.cover) e.cover = o.cover; ch = true; }
      }
      if (ch) s('hist', h); return ch;
    },
    exportAll: () => JSON.stringify({ app: 'justk-mobile', v: 1, fav: g('fav', []), hist: g('hist', {}) }),
    importAll(t) {
      const d = JSON.parse(t); if (!d || d.app !== 'justk-mobile') throw new Error('File không đúng định dạng');
      if (Array.isArray(d.fav)) s('fav', d.fav); if (d.hist && typeof d.hist === 'object') s('hist', d.hist);
    }
  };
})(window.JKM);

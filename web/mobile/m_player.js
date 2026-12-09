/* Thuộc: MOBILE (nhạc). Làm: bộ phát nhạc dùng chung (hàng chờ, phát / tạm dừng, trước / sau, xáo trộn, lặp, tua) và thông tin trên màn hình khóa (Media Session). Không làm: vẽ giao diện (m_music.js), lấy nhạc từ nguồn (đợt 2: Google Drive). */
window.JKM = window.JKM || {};
(function (M) {
  const a = new Audio(); a.preload = 'metadata';
  const P = { q: [], i: -1, shuffle: false, repeat: 'off', hist: [], fn: [] };
  const emit = t => P.fn.forEach(f => { try { f(t); } catch (e) {} });
  const ms = 'mediaSession' in navigator ? navigator.mediaSession : null;
  P.on = f => P.fn.push(f);
  P.cur = () => P.q[P.i] || null;
  P.paused = () => a.paused;
  P.time = () => ({ t: a.currentTime || 0, d: isFinite(a.duration) ? a.duration : 0 });
  function meta(t) {
    if (!ms || !window.MediaMetadata) return;
    ms.metadata = new MediaMetadata({ title: t.title, artist: t.artist || '', artwork: t.cover ? [{ src: t.cover }] : [] });
  }
  function load(i, play) {
    const t = P.q[i]; if (!t) return;
    P.i = i; a.src = t.src; meta(t); emit('track');
    if (play !== false) a.play().catch(() => emit('state'));
  }
  P.setQueue = (list, i, shuf) => { P.q = list.slice(); P.hist = []; P.shuffle = !!shuf; load(Math.max(0, Math.min(i || 0, P.q.length - 1))); emit('mode'); };
  P.toggle = () => { if (!P.cur()) return; if (a.paused) a.play().catch(() => {}); else a.pause(); };
  P.pause = () => a.pause();
  P.next = auto => {
    const n = P.q.length; if (!n) return;
    if (auto && P.repeat === 'one') { a.currentTime = 0; a.play().catch(() => {}); return; }
    let k;
    if (P.shuffle && n > 1) { do { k = Math.floor(Math.random() * n); } while (k === P.i); }
    else { k = P.i + 1; if (k >= n) { if (P.repeat === 'all' || !auto) k = 0; else { a.pause(); a.currentTime = 0; emit('state'); return; } } }
    P.hist.push(P.i); if (P.hist.length > 200) P.hist.shift(); load(k);
  };
  P.prev = () => {
    if (a.currentTime > 3) { a.currentTime = 0; return; }
    if (P.hist.length) { load(P.hist.pop()); return; }
    load(P.i > 0 ? P.i - 1 : P.q.length - 1);
  };
  P.seek = f => { if (isFinite(a.duration) && a.duration > 0) a.currentTime = Math.max(0, Math.min(1, f)) * a.duration; };
  P.setShuffle = v => { P.shuffle = !!v; emit('mode'); };
  P.cycleRepeat = () => { P.repeat = P.repeat === 'off' ? 'all' : P.repeat === 'all' ? 'one' : 'off'; emit('mode'); };
  a.addEventListener('play', () => emit('state')); a.addEventListener('pause', () => emit('state'));
  a.addEventListener('timeupdate', () => emit('time')); a.addEventListener('loadedmetadata', () => emit('time'));
  a.addEventListener('ended', () => P.next(true));
  a.addEventListener('error', () => emit('error'));
  if (ms) {
    const h = (n, f) => { try { ms.setActionHandler(n, f); } catch (e) {} };
    h('play', () => a.play().catch(() => {})); h('pause', () => a.pause()); h('previoustrack', () => P.prev()); h('nexttrack', () => P.next(false));
    h('seekto', e => { if (e && isFinite(e.seekTime)) a.currentTime = e.seekTime; });
  }
  M.player = P;
})(window.JKM);

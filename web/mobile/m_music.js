/* Thuộc: MOBILE (nhạc). Làm: thanh phát mỏng ở đáy, trang Thư viện nhạc (tạm: chọn file nhạc từ máy) và trang Đang phát (bìa, sóng tua, nút điều khiển). Không làm: bộ phát (m_player.js), nguồn Google Drive (đợt 2), điều hướng chung (m_app.js). */
window.JKM = window.JKM || {};
(function (M) {
  const ic = M.ic, P = M.player, T = [];
  const esc = s => String(s == null ? '' : s).replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
  const fmt = s => { s = Math.floor(s || 0); return Math.floor(s / 60) + ':' + String(s % 60).padStart(2, '0'); };
  const cv = (el, t) => { const u = t && t.cover; el.style.backgroundImage = u ? 'url("' + u.replace(/"/g, '%22') + '")' : ''; el.innerHTML = u ? '' : ic('music'); };
  function parse(f) {
    const n = f.name.replace(/\.[^.]+$/, ''), i = n.indexOf(' - ');
    return { id: f.name + '|' + f.size, src: URL.createObjectURL(f), title: (i > 0 ? n.slice(i + 3) : n).trim(), artist: i > 0 ? n.slice(0, i).trim() : '', cover: '' };
  }
  // Thanh phát mỏng
  const mini = document.createElement('div'); mini.id = 'm-mini'; mini.hidden = true; mini.title = 'Mở trang Đang phát';
  mini.innerHTML = '<div class="mc cv"></div><div class="mt"><b></b><span></span></div><button class="mb" title="Phát hoặc tạm dừng"></button><i class="pg"></i>';
  document.body.appendChild(mini);
  const mb = mini.querySelector('.mb');
  mini.onclick = e => {
    if (e.target.closest('.mb')) { P.toggle(); return; }
    location.hash = '#/np';
  };
  // Trang Đang phát
  let npEl = null, wvB = null;
  const seeded = s => { let h = 7; for (let i = 0; i < s.length; i++) h = (h * 31 + s.charCodeAt(i)) >>> 0; const o = []; let p = 0.5; for (let i = 0; i < 60; i++) { h = (h * 1103515245 + 12345) >>> 0; p = 0.55 * p + 0.45 * ((h >>> 8) % 100) / 100; o.push(8 + Math.round(p * 36)); } return o; };
  const wave = (s, cls) => '<svg class="' + cls + '" viewBox="0 0 240 48" preserveAspectRatio="none">' + seeded(s).map((h, i) => '<rect x="' + (i * 4) + '" y="' + ((48 - h) / 2) + '" width="2.4" height="' + h + '" rx="1.2"/>').join('') + '</svg>';
  const pIcon = () => ic(P.paused() ? 'play' : 'pause');
  function sync(what) {
    const t = P.cur(); document.body.classList.toggle('hq', !!t); mini.hidden = !t || document.body.classList.contains('npg');
    if (what === 'track' && t) { mini.querySelector('b').textContent = t.title; mini.querySelector('span').textContent = t.artist; cv(mini.querySelector('.mc'), t); }
    if (what === 'track' || what === 'state') { mb.innerHTML = pIcon(); const b = document.getElementById('np-pp'); if (b) b.innerHTML = pIcon(); }
    const x = P.time(), f = x.d ? x.t / x.d : 0; mini.querySelector('.pg').style.transform = 'scaleX(' + f + ')';
    if (npEl && npEl.isConnected) {
      if (what === 'track') drawNp(); else if (what === 'mode') modeNp();
      if (wvB) wvB.style.setProperty('--p', (f * 100) + '%');
      const a = document.getElementById('np-a'), b = document.getElementById('np-b'); if (a) a.textContent = fmt(x.t); if (b) b.textContent = fmt(x.d);
    }
  }
  P.on(sync);
  function modeNp() {
    const s = document.getElementById('np-sh'), r = document.getElementById('np-rp'); if (!s || !r) return;
    s.classList.toggle('on', P.shuffle); r.classList.toggle('on', P.repeat !== 'off'); r.dataset.m = P.repeat === 'one' ? '1' : '';
    s.title = P.shuffle ? 'Tắt xáo trộn' : 'Bật xáo trộn'; r.title = P.repeat === 'off' ? 'Lặp lại: tắt' : P.repeat === 'all' ? 'Lặp lại: cả danh sách' : 'Lặp lại: một bài';
  }
  function drawNp() {
    const t = P.cur(); if (!t) return;
    npEl.innerHTML = '<div class="np-bg"></div><div class="np-cv cv"></div><h1 class="np-t">' + esc(t.title) + '</h1><div class="np-ar">' + esc(t.artist || 'Chưa rõ nghệ sĩ') + '</div>' +
      '<div class="wv" id="np-wv" title="Chạm hoặc kéo để tua">' + wave(t.id, 'a') + wave(t.id, 'b') + '</div><div class="np-tm"><span id="np-a">0:00</span><span id="np-b">0:00</span></div>' +
      '<div class="np-ct"><button id="np-sh" class="sm">' + ic('shuffle') + '</button><button id="np-pv" title="Bài trước">' + ic('prev') + '</button><button id="np-pp" class="big" title="Phát hoặc tạm dừng">' + pIcon() + '</button><button id="np-nx" title="Bài sau">' + ic('next') + '</button><button id="np-rp" class="sm">' + ic('repeat') + '<b>1</b></button></div>';
    cv(npEl.querySelector('.np-cv'), t); const bg = npEl.querySelector('.np-bg'); if (t.cover) bg.style.backgroundImage = 'url("' + t.cover.replace(/"/g, '%22') + '")';
    wvB = npEl.querySelector('.wv .b'); modeNp();
    document.getElementById('np-pp').onclick = () => P.toggle(); document.getElementById('np-pv').onclick = () => P.prev(); document.getElementById('np-nx').onclick = () => P.next(false);
    document.getElementById('np-sh').onclick = () => P.setShuffle(!P.shuffle); document.getElementById('np-rp').onclick = () => P.cycleRepeat();
    const w = document.getElementById('np-wv'), go = e => { const r = w.getBoundingClientRect(); P.seek((e.clientX - r.left) / r.width); };
    w.onpointerdown = e => { w.setPointerCapture(e.pointerId); go(e); w.onpointermove = go; }; w.onpointerup = w.onpointercancel = () => { w.onpointermove = null; };
    sync('time');
  }
  function np(c) {
    c.head('Đang phát', true); c.nav(''); document.body.classList.add('npg'); mini.hidden = true;
    c.main.innerHTML = '<div class="np"></div>'; npEl = c.main.firstChild;
    if (!P.cur()) { npEl.innerHTML = '<p class="mut">Chưa có bài nào đang phát. Vào Thư viện để chọn nhạc.</p>'; return; }
    drawNp();
  }
  // Trang Thư viện nhạc
  function lib(c) {
    c.head('Thư viện nhạc'); c.nav('mus'); const cur = P.cur();
    c.main.innerHTML = '<div class="acts"><button class="pri pill" id="lb-pl" title="Phát cả danh sách từ đầu">' + ic('play') + 'Phát</button><button class="pill" id="lb-sh" title="Phát cả danh sách theo thứ tự ngẫu nhiên">' + ic('shuffle') + 'Xáo trộn</button><button class="pill" id="lb-add" title="Chọn file nhạc từ bộ nhớ máy">' + ic('plus') + 'Thêm nhạc</button></div>' +
      '<input type="file" id="lb-fi" accept="audio/*" multiple hidden>' +
      (T.length ? '<div class="tl">' + T.map((t, i) => '<a class="tr' + (cur && cur.id === t.id ? ' on' : '') + '" data-i="' + i + '" title="Phát bài này"><span class="n">' + String(i + 1).padStart(2, '0') + '</span><span class="m"><b>' + esc(t.title) + '</b><i>' + esc(t.artist || 'Chưa rõ nghệ sĩ') + '</i></span></a>').join('') + '</div>' :
        '<p class="mut">Chưa có bài nào. Bấm Thêm nhạc để chọn file từ máy (danh sách này mất khi đóng app). Nhạc từ Google Drive sẽ thêm ở đợt sau.</p>');
    const fi = document.getElementById('lb-fi');
    document.getElementById('lb-add').onclick = () => fi.click();
    fi.onchange = () => { for (const f of fi.files) if (/^audio\//.test(f.type) || /\.(mp3|flac|m4a|aac|ogg|opus|wav)$/i.test(f.name)) T.push(parse(f)); lib(c); };
    document.getElementById('lb-pl').onclick = () => { if (T.length) { P.setQueue(T, 0, false); location.hash = '#/np'; } else c.toast('Chưa có bài nào'); };
    document.getElementById('lb-sh').onclick = () => { if (T.length) { P.setQueue(T, Math.floor(Math.random() * T.length), true); location.hash = '#/np'; } else c.toast('Chưa có bài nào'); };
    c.main.querySelectorAll('.tr').forEach(a => a.onclick = () => { P.setQueue(T, +a.dataset.i, P.shuffle); lib(c); });
  }
  M.music = { lib, np, refresh: () => sync('track'), tracks: () => T };
})(window.JKM);

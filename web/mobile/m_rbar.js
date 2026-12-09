/* Thuộc: MOBILE (thanh trang đọc). Làm: thanh trên cùng của trang đọc: quay lại, miniplayer mỏng (bìa, tên bài, phát / tạm dừng, trước, sau), chọn danh sách phát, Thư viện nhạc, Theo dõi; mặc định ẩn, chỉ hiện khi cuộn lên, ẩn khi cuộn xuống. Không làm: bộ phát (m_player.js), trang nhạc (m_music.js), điều hướng chung (m_app.js). */
window.JKM = window.JKM || {};
(function (M) {
  const ic = M.ic, P = M.player;
  const esc = s => String(s == null ? '' : s).replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
  const bar = document.createElement('div'); bar.id = 'm-rbar';
  bar.innerHTML = '<button class="rb-bk" title="Quay lại">' + ic('back') + '</button><div class="rm" title="Mở trang Đang phát"><div class="mc cv"></div><div class="mt"><b></b><span></span></div></div><button class="rb-pv" title="Bài trước">' + ic('prev') + '</button><button class="rb-pp" title="Phát hoặc tạm dừng"></button><button class="rb-nx" title="Bài sau">' + ic('next') + '</button><button class="rb-pl" title="Chọn danh sách phát">' + ic('list') + '</button><a href="#/m" title="Thư viện nhạc">' + ic('music') + '</a><a href="#/f" title="Theo dõi">' + ic('mark') + '</a><div class="pop" hidden></div>';
  document.body.appendChild(bar);
  const q = s => bar.querySelector(s), pop = q('.pop');
  function paint() {
    const t = P.cur(), mc = q('.mc'); q('b').textContent = t ? t.title : 'Chưa phát nhạc'; q('span').textContent = t ? (t.artist || '') : '';
    mc.style.backgroundImage = t && t.cover ? 'url("' + t.cover.replace(/"/g, '%22') + '")' : ''; mc.innerHTML = t && t.cover ? '' : ic('music'); q('.rb-pp').innerHTML = ic(P.paused() ? 'play' : 'pause');
  }
  P.on(w => { if (w === 'track' || w === 'state') paint(); }); paint();
  const hide = () => { bar.classList.remove('show'); pop.hidden = true; };
  let y = 0, up = 0;   // chỉ đọc scrollY, ghi class khi đổi trạng thái; không bộ hẹn giờ
  addEventListener('scroll', () => {
    if (!document.body.classList.contains('rd')) return;
    const n = scrollY, d = n - y; y = n;
    if (d < 0) { up -= d; if (up > 14) bar.classList.add('show'); } else if (d > 0) { up = 0; if (bar.classList.contains('show')) hide(); }
  }, { passive: true });
  q('.rb-bk').onclick = () => { if (history.length > 1) history.back(); else location.hash = '#/'; };
  q('.rm').onclick = () => { location.hash = P.cur() ? '#/np' : '#/m'; };
  q('.rb-pv').onclick = () => { if (P.cur()) P.prev(); }; q('.rb-pp').onclick = () => P.toggle(); q('.rb-nx').onclick = () => { if (P.cur()) P.next(false); };
  q('.rb-pl').onclick = () => {
    if (!pop.hidden) { pop.hidden = true; return; }
    const T = M.music.tracks(), cur = P.cur();
    pop.innerHTML = '<div class="ph"><b>Danh sách phát</b><button class="px" title="Đóng danh sách">' + ic('close') + '</button></div>' + (T.length ? T.map((t, i) => '<a class="pi' + (cur && cur.id === t.id ? ' on' : '') + '" data-i="' + i + '" title="Phát bài này"><span>' + String(i + 1).padStart(2, '0') + '</span><i>' + esc(t.title) + '</i></a>').join('') : '<p class="mut">Chưa có bài nào. Vào Thư viện nhạc để thêm.</p>'); pop.hidden = false;
  };
  pop.onclick = e => {
    if (e.target.closest('.px')) { pop.hidden = true; return; }
    const a = e.target.closest('.pi'); if (a) { P.setQueue(M.music.tracks(), +a.dataset.i, P.shuffle); pop.hidden = true; }
  };
  M.rbar = { hide };
})(window.JKM);

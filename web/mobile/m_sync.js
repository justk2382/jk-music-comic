/* Thuộc: MOBILE (kho lịch sử đọc dùng chung). Làm: gửi lịch sử đọc của máy lên Worker (/api/hist) và nhập phần mới từ app máy tính về, chạy khi mở app, khi quay lại app và sau mỗi chương đọc; cần đã nhập mã đăng nhập. Không làm: lưu dữ liệu (m_store.js), vẽ giao diện (m_app.js). */
window.JKM = window.JKM || {};
(function (M) {
  const B = String(M.base || '').replace(/\/$/, ''); let busy = false, again = false, t = 0;
  async function run() {
    const tok = M.login && M.login.token(); if (!tok) return false;
    if (busy) { again = true; return false; } busy = true;
    try {
      const r = await fetch(B + '/api/hist', { method: 'POST', headers: { 'content-type': 'application/json', 'x-auth': tok }, body: JSON.stringify(M.store.syncBody()) });
      const d = await r.json(); if (!d || !d.ok) return false;
      const ch = M.store.mergeHist(d.hist, d.clr || 0); if (ch && M.onSync) M.onSync(); return ch;
    } catch (e) { return false; } finally { busy = false; if (again) { again = false; setTimeout(run, 1500); } }
  }
  M.sync = { run, soon() { clearTimeout(t); t = setTimeout(run, 2000); } };
  addEventListener('visibilitychange', () => { if (document.visibilityState === 'visible') run(); });
  run();
})(window.JKM);

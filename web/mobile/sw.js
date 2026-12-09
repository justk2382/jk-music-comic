/* Thuộc: MOBILE. Làm: cho phép cài ứng dụng và mở nhanh khung giao diện khi mạng yếu. Không làm: lưu dữ liệu truyện, ảnh, nhạc. */
const C = 'jkm-shell-10';
self.addEventListener('install', e => { self.skipWaiting(); e.waitUntil(caches.open(C).then(c => c.addAll(['/', '/m.css', '/m_cfg.js', '/m_icons.js', '/m_theme.js', '/m_store.js', '/m_login.js', '/m_sync.js', '/m_api.js', '/m_player.js', '/m_music.js', '/m_cmt.js', '/m_rbar.js', '/m_app.js']))); });
self.addEventListener('activate', e => e.waitUntil(caches.keys().then(ks => Promise.all(ks.filter(k => k !== C).map(k => caches.delete(k)))).then(() => self.clients.claim())));
self.addEventListener('fetch', e => {
  const u = new URL(e.request.url);
  if (e.request.method !== 'GET' || u.origin !== location.origin || u.pathname.startsWith('/api/') || u.pathname === '/img') return;
  e.respondWith(fetch(e.request).then(r => { const k = r.clone(); caches.open(C).then(c => c.put(e.request, k)); return r; }).catch(() => caches.match(e.request)));
});

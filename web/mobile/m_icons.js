/* Thuộc: MOBILE. Làm: bộ biểu tượng SVG nét đơn dùng chung (JKM.ic('tên')). Không làm: logic, kiểu dáng (m.css). */
window.JKM = window.JKM || {};
(function (M) {
  const P = {
    compass: '<circle cx="12" cy="12" r="9"/><path d="M15.5 8.5l-2 5-5 2 2-5z"/>',
    mark: '<path d="M6 4h12v16l-6-4-6 4z"/>',
    music: '<path d="M9 18V6l10-2v12"/><circle cx="6.5" cy="18" r="2.5"/><circle cx="16.5" cy="16" r="2.5"/>',
    gear: '<circle cx="12" cy="12" r="3"/><path d="M12 3v3M12 18v3M3 12h3M18 12h3M5.6 5.6l2.1 2.1M16.3 16.3l2.1 2.1M18.4 5.6l-2.1 2.1M7.7 16.3l-2.1 2.1"/>',
    search: '<circle cx="11" cy="11" r="6"/><path d="M16 16l4 4"/>',
    back: '<path d="M15 5l-7 7 7 7"/>',
    play: '<path d="M8 5l11 7-11 7z"/>',
    pause: '<path d="M8 5v14M16 5v14"/>',
    prev: '<path d="M18 5l-9 7 9 7z"/><path d="M6 5v14"/>',
    next: '<path d="M6 5l9 7-9 7z"/><path d="M18 5v14"/>',
    shuffle: '<path d="M3 7h3c4 0 6 10 10 10h4M3 17h3c1.4 0 2.6-.9 3.6-2.2M14 9c.9-1.3 1.8-2 3-2h3"/><path d="M18 4l3 3-3 3M18 14l3 3-3 3"/>',
    repeat: '<path d="M4 11V9a3 3 0 013-3h12M16 3l3 3-3 3M20 13v2a3 3 0 01-3 3H5M8 15l-3 3 3 3"/>',
    plus: '<path d="M12 5v14M5 12h14"/>',
    list: '<path d="M4 6h11M4 11h11M4 16h6"/><path d="M19 8v8"/><circle cx="17" cy="16" r="2"/>',
    close: '<path d="M6 6l12 12M18 6L6 18"/>'
  };
  const FILL = { play: 1 };
  M.ic = n => '<svg viewBox="0 0 24 24"' + (FILL[n] ? ' class="f"' : '') + '>' + (P[n] || '') + '</svg>';
})(window.JKM);

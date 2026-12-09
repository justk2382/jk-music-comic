/* Thuộc: MOBILE. Làm: hai giao diện (Trắng, Mica trong) cho app và riêng cho trang đọc; lưu lựa chọn trong máy. Không làm: kiểu dáng (m.css), vẽ trang cài đặt (m_app.js). */
window.JKM = window.JKM || {};
(function (M) {
  const OK = ['white', 'mica'];
  const get = (k, d) => { try { const v = localStorage.getItem('jkm_' + k); return OK.indexOf(v) >= 0 ? v : d; } catch (e) { return d; } };
  const put = (k, v) => { try { localStorage.setItem('jkm_' + k, v); } catch (e) {} };
  M.theme = {
    app: () => get('theme', 'white'),
    reader: () => get('rtheme', get('theme', 'white')),
    set(which, v) { if (OK.indexOf(v) >= 0) put(which === 'reader' ? 'rtheme' : 'theme', v); },
    apply(reading) { document.documentElement.dataset.theme = reading ? M.theme.reader() : M.theme.app(); }
  };
  M.theme.apply(false);
})(window.JKM);

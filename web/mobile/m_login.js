/* Thuộc: MOBILE (đăng nhập website). Làm: nhận mã đăng nhập tạo từ app máy tính (Cài đặt > COMIC > Nguồn & tài khoản > Tạo mã), lưu trong máy (localStorage jkm_auth), cho biết trạng thái / hạn, đăng xuất. Không làm: gửi token đi (m_api.js gửi qua header), vẽ giao diện (m_app.js). */
window.JKM = window.JKM || {};
(function (M) {
  const J = /^eyJ[\w-]+\.[\w-]+\.[\w-]*$/, b64 = s => atob(s.replace(/-/g, '+').replace(/_/g, '/'));
  let a = ''; try { a = localStorage.getItem('jkm_auth') || ''; } catch (e) {} if (!J.test(a)) a = '';
  function parse(code) {
    code = String(code || '').replace(/\s+/g, ''); if (J.test(code)) return code;
    const m = code.match(/^JK1\.([\w-]+)$/); let o = null;
    if (m) { try { o = JSON.parse(b64(m[1])); } catch (e) {} }
    if (!o || !J.test(o.a || '')) throw new Error('Mã không đúng: hãy sao chép lại nguyên mã từ app máy tính');
    return o.a;
  }
  function exp(t) { try { return (JSON.parse(b64(t.split('.')[1])).exp || 0) * 1000; } catch (e) { return 0; } }
  const save = v => { a = v; try { v ? localStorage.setItem('jkm_auth', v) : localStorage.removeItem('jkm_auth'); } catch (e) {} };
  M.login = {
    token: () => a,
    set(code) { const t = parse(code); if (exp(t) && exp(t) < Date.now()) throw new Error('Mã đã hết hạn: tạo mã mới trên máy tính'); save(t); },
    clear: () => save(''),
    status() { if (!a) return 'Chưa đăng nhập (đọc được chương công khai).'; const e = exp(a); return e && e < Date.now() ? 'Đăng nhập đã hết hạn: tạo mã mới trên máy tính.' : 'Đã đăng nhập' + (e ? ' (hết hạn khoảng ' + new Date(e).toLocaleDateString('vi-VN') + ')' : '') + '.'; }
  };
})(window.JKM);

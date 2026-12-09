/* Thuộc: MOBILE. Làm: lấy truyện, chương, ảnh chương từ website goctruyentranh qua máy chủ trung gian của chính bạn (/api/p, /img; bản app Android gọi qua địa chỉ M.base trong m_cfg.js); bản chuyển từ modules/comic/cm_gtt.py. Làm thêm (3.2.4): gửi bình luận / trả lời và thả cảm xúc (như PC, cm_cmt.py). Không làm: lưu dữ liệu (m_store.js), vẽ giao diện (m_app.js, m_cmt.js). */
window.JKM = window.JKM || {};
(function (M) {
  const B = String(M.base || '').replace(/\/$/, '');
  let host = ''; try { host = localStorage.getItem('jkm_host') || ''; } catch (e) {}
  let ck = { h: '', c: '' }; try { ck = JSON.parse(localStorage.getItem('jkm_ck')) || ck; } catch (e) {}
  const abs = u => { u = String(u || ''); if (u.startsWith('//')) return 'https:' + u; return u.startsWith('/') ? host + u : u; };
  const qs = a => a.map(([k, v]) => k + '=' + encodeURIComponent(v)).join('&');
  async function req(path, post) {
    const o = { headers: {} }; if (post) { o.method = 'POST'; o.headers['content-type'] = 'application/x-www-form-urlencoded; charset=UTF-8'; o.body = new URLSearchParams(post).toString(); }
    if (ck.c) { o.headers['x-ck'] = ck.c; o.headers['x-ck-host'] = ck.h; }
    if (M.login && M.login.token()) o.headers['x-auth'] = M.login.token();
    const r = await fetch(B + '/api/p?path=' + encodeURIComponent(path), o);
    const h = r.headers.get('x-host'), c = r.headers.get('x-ck');
    if (h) { host = h; try { localStorage.setItem('jkm_host', h); } catch (e) {} }
    if (h && c) { ck = { h, c }; try { localStorage.setItem('jkm_ck', JSON.stringify(ck)); } catch (e) {} }
    const t = await r.text(); if (!r.ok) throw new Error(t.slice(0, 160) || ('Lỗi ' + r.status)); return t;
  }
  async function json(path, post) { const t = await req(path, post); try { return JSON.parse(t); } catch (e) { throw new Error('Website không trả dữ liệu (có thể bị chặn hoặc đổi tên miền)'); } }
  const item = d => ({ id: d.nameEn || '', title: d.name || '(không tên)', cover: abs(d.photo) });
  const txt = s => new DOMParser().parseFromString(String(s || '').replace(/<[^>]+>/g, ' '), 'text/html').body.textContent.replace(/\s+/g, ' ').trim();
  const lst = r => ({ items: (r.data || []).filter(d => d.nameEn).map(d => { const it = item(d); const ns = d.chapterLatest || [], ds = d.chapterLatestDate || []; if (ns.length) it.lat = String(ns[0]).slice(0, 20); it.lats = ns.slice(0, 2).map((n, k) => ({ n: String(n).slice(0, 20), d: String(ds[k] || '').slice(0, 30) })); return it; }), more: !!r.next });
  async function search(q, page) {
    const j = await json('/api/v2/search?' + qs([['p', page || 0], ['searchValue', q || '']]));
    if (!j.status) throw new Error((j.messages || ['Website từ chối tìm kiếm'])[0]); return lst(j.result || {});
  }
  function cards(t) {
    const out = [];
    for (const c of t.split(/(?=<div class="col-[^"]*card-reader")/).slice(1)) {
      const m = c.match(/data-card="([^"]+)" title="([^"]*)"/); if (!m) continue;
      const cv = c.match(/data-original="([^"]+)"/), ch = c.match(/href='\/truyen\/[^'\/]+\/chuong-([^'\/]+)'/);
      const it = item({ nameEn: m[1], name: txt(m[2]), photo: cv ? txt(cv[1]) : '' }); if (ch) it.lat = txt(ch[1]).slice(0, 20); out.push(it);
    }
    return out;
  }
  async function recent(page) {
    page = page || 0;
    try {
      const j = await json('/api/v2/home/filter?' + qs([['p', page], ['value', 'all'], ['extraData', '']]));
      if (!j.status) throw new Error((j.messages || ['Website từ chối'])[0]);
      const r = lst(j.result || {}); if (r.items.length || page > 0) return r;
    } catch (e) { if (page > 0) throw e; }
    const items = cards(await req('/'));
    if (!items.length) throw new Error('Không đọc được danh sách cập nhật ở trang chủ (có thể bị chặn hoặc đổi giao diện website)');
    return { items, more: false };
  }
  async function follows(page) {
    const j = await json('/api/v2/home/filter?' + qs([['p', page || 0], ['value', 'follow'], ['extraData', '']]));
    if (!j.status) throw new Error((j.messages || ['Website từ chối (có thể chưa đăng nhập)'])[0]); const r = lst(j.result || {}); r.items.forEach(i => { i.panel = 1; }); return r;
  }
  async function comments(slug, num, page) {
    const d = await raw(slug), j = await json('/api/comic/comments?' + qs([['value', d.cid], ['extraData', num || ''], ['p', page || 0]]));
    if (!j.status) throw new Error((j.messages || ['Website từ chối bình luận'])[0]);
    const r = j.result || {};
    const mk = (c, nm) => ({ id: String(c.id == null ? '' : c.id).slice(0, 40), rx: { LIKE: parseInt(c.like, 10) || 0, CARE: parseInt(c.care, 10) || 0, HAHA: parseInt(c.haha, 10) || 0, SAD: parseInt(c.sad, 10) || 0, ANGRY: parseInt(c.angry, 10) || 0 }, name: txt(c.username), time: txt(c.dateTime), text: txt(String(c.content || '').replace(/@@([^@]+)@@/g, (m, id) => '#' + (nm[id] || ''))), re: ['like', 'care', 'haha', 'sad', 'angry'].reduce((a, k) => a + (parseInt(c[k], 10) || 0), 0) });
    const items = (r.comments || []).slice(0, 60).filter(c => c && typeof c === 'object').map(c => { const ks = (c.childrenComments || []).slice(0, 50).filter(k => k && typeof k === 'object'), nm = {}; [c].concat(ks).forEach(x => { nm[String(x.id)] = txt(x.username); }); const o = mk(c, nm); o.kids = ks.map(k => mk(k, nm)); return o; });
    return { items, more: !!r.hasMore };
  }
  const IDR = /^[\w\-]{1,40}$/;
  async function sendComment(slug, num, text, parent, tag) {
    // 3.2.4: POST /api/user/addComment như PC (cm_cmt.send); trả lời = parentCommentId (mã gốc) + thẻ @@mã@@ ở đầu nội dung
    let t = String(text || '').trim(); if (t.length < 5) throw new Error('Bình luận cần ít nhất 5 ký tự'); if (t.length > 500) throw new Error('Bình luận tối đa 500 ký tự');
    parent = String(parent || ''); tag = String(tag || ''); if ((parent && !IDR.test(parent)) || (tag && !IDR.test(tag))) throw new Error('Mã bình luận không hợp lệ');
    if (tag && t.indexOf('@@' + tag + '@@') < 0) t = '@@' + tag + '@@ ' + t;
    const d = await raw(slug), post = { comicId: d.cid, chapterNumber: String(num || '').slice(0, 20), content: t, type: '' }; if (parent) post.parentCommentId = parent;
    const j = await json('/api/user/addComment', post); if (!j.status) throw new Error((j.messages || ['Website từ chối bình luận (có thể chưa đăng nhập)'])[0]);
    const r = j.result && typeof j.result === 'object' ? j.result : {}, msg = txt(r.message).slice(0, 160);
    if (r.wait) return { posted: false, msg: msg || 'Bạn gửi quá nhanh, hãy đợi giây lát' }; return { posted: true, msg };
  }
  async function react(root, index, typ) {
    // 3.2.4: POST /api/user/addReactComment như PC (cm_cmt.act): index 0 = bình luận gốc, i = trả lời thứ i (từ 1); trả '01' thêm / đổi, '02' gỡ
    if (!IDR.test(String(root)) || ['LIKE', 'CARE', 'HAHA', 'SAD', 'ANGRY'].indexOf(typ) < 0) throw new Error('Cảm xúc không hợp lệ');
    const j = await json('/api/user/addReactComment', { index: String(Math.max(0, Math.min(parseInt(index, 10) || 0, 200))), commentId: String(root), type: typ });
    if (!j.status) throw new Error((j.messages || ['Website từ chối (có thể chưa đăng nhập)'])[0]); if (String(j.result) === '00') throw new Error('Website không nhận cảm xúc này'); return String(j.result);
  }
  const RAW = {};
  async function raw(slug) {
    slug = String(slug).toLowerCase().replace(/[^a-z0-9\-]/g, ''); if (!slug) throw new Error('Thiếu mã truyện');
    if (RAW[slug]) return RAW[slug];
    const t = await req('/truyen/' + slug);
    const m = t.match(/const comic = \{\s*id:\s*["'`](\d+)["'`]/); if (!m) throw new Error('Không đọc được trang truyện (có thể bị chặn hoặc đổi giao diện website)');
    const n = t.match(/itemprop="name" content="([^"]*)"/), c = t.match(/property="og:image" content="([^"]*)"/);
    const g = p => (t.match(p) || [null, ''])[1];
    const au = txt(g(/Tác giả:\s*<span[^>]*>(.*?)<\/span>/s));
    const tags = [...t.matchAll(/href="\/danh-sach\?category=[A-Z0-9]+"[^>]*>.*?<span>([^<]*)<\/span>\s*<\/div>/gs)].map(x => txt(x[1])).slice(0, 12);
    return (RAW[slug] = { cid: m[1], id: slug, title: n ? txt(n[1]) : slug, cover: c ? abs(c[1]) : '', desc: txt(g(/<div class="v-card-text[^"]*text-secondary[^"]*">(.*?)<\/div>/s)).replace(/\*\*/g, '').slice(0, 900),
      status: txt(g(/Trạng thái:\s*<span[^>]*>(.*?)<\/span>/s)), author: /^(updating|đang cập nhật)$/i.test(au) ? '' : au, tags, links: [...new Set([...t.matchAll(new RegExp('href="/truyen/' + slug + '/chuong-([^"/]+)"', 'g'))].map(x => x[1]))] });
  }
  async function chapters(slug) {
    const d = await raw(slug); let out = [];
    try {
      const j = await json('/api/comic/' + d.cid + '/chapter?' + qs([['offset', 0], ['limit', -1]]));
      for (const c of (j.result || {}).chapters || []) { if (c.display === false || c.numberChapter == null || c.numberChapter === '') continue; out.push({ num: String(c.numberChapter), title: !c.name || c.name === 'N/A' ? '' : c.name }); }
    } catch (e) { if (!d.links.length) throw e; }
    if (!out.length) out = d.links.map(n => ({ num: n, title: '' }));
    return out.sort((a, b) => (parseFloat(a.num) || 0) - (parseFloat(b.num) || 0));
  }
  async function pages(slug, num) {
    const d = await raw(slug);
    const j = await json('/api/chapter/loadAll', { comicId: d.cid, chapterNumber: num, nameEn: slug });
    if (!j.status) throw new Error((j.messages || ['Website từ chối tải chương'])[0]);
    const r = j.result || {}; if (!r.state) throw new Error(String(r.message || 'Website không trả ảnh chương'));
    if (r.codeState === '01') throw new Error(M.login && M.login.token() ? 'Chương này cần đăng nhập: mã đăng nhập có thể đã hết hạn, tạo mã mới trên máy tính (Cài đặt > Đăng nhập website)' : 'Chương này cần đăng nhập: vào Cài đặt > Đăng nhập website và dán mã từ app máy tính');
    if (r.codeState === '02') throw new Error('Chương này cần tài khoản cấp 2+ trên website (chưa hỗ trợ)');
    if (r.codeState === '03') throw new Error(String(r.message || 'Chương bị khóa'));
    return (r.data || []).filter(Boolean).map(u => abs(String(u).replace('/c/code', '/c/web')));
  }
  async function setFollow(slug, on) {
    // 3.2.0: bật/tắt theo dõi trên website; chỉ gửi khi website đang ở trạng thái khác
    const ids = new Set(); let full = false;
    for (let p = 0; p < 40; p++) { const r = await follows(p); r.items.forEach(i => ids.add(i.id)); if (!r.more) { full = true; break; } }
    if (!full) throw new Error('Danh sách theo dõi quá dài, không đọc hết');
    if (ids.has(slug) === !!on) return 'same';
    const d = await raw(slug); return json('/api/comic/follow', { comicId: d.cid, push: 'false', followSessionId: '' });
  }
  async function track(slug, num) {
    // 3.2.0: báo website đã đọc chương để lịch sử đọc đồng bộ
    await raw(slug); return json('/api/user/tracking', { width: String(Math.round(innerWidth) || 1080), name: 'false|' + slug, number: String(num), direct: 'false' });
  }
  M.api = { search, recent, raw, chapters, pages, comments, sendComment, react, follows, setFollow, track, img: u => B + '/img?u=' + encodeURIComponent(u) };
})(window.JKM);

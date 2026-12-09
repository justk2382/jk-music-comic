/* Thuộc: MOBILE. Làm: giao diện và điều hướng (Khám phá và Theo dõi tải hết danh sách không nút Xem thêm, Tìm, Thư viện nhạc, Đang phát, Truyện kèm bình luận truyện, Đọc nhiều chương liên tục kèm bình luận; bình luận ở m_cmt.js, thanh trên trang đọc ở m_rbar.js, Cài đặt; nút Back của điện thoại lùi theo màn hình). Không làm: gọi mạng (m_api.js), lưu dữ liệu (m_store.js). */
(function (M) {
  const $ = s => document.querySelector(s), A = M.api, S = M.store, T = M.theme, ic = M.ic;
  const esc = s => String(s == null ? '' : s).replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
  const main = $('#m-main'); let tok = 0;
  function toast(t) { const e = $('#m-toast'); e.textContent = t; e.hidden = false; clearTimeout(toast.t); toast.t = setTimeout(() => e.hidden = true, 2600); }
  const cardH = it => '<a class="card pc' + (it.panel && it.lats && it.lats.length ? ' pn' : '') + '" href="#/c/' + esc(it.id) + '" title="' + esc(it.title) + '"><div class="cv" data-cv="' + esc(it.cover) + '"><b class="ct">' + esc(it.title) + '</b>' + (!it.panel && (it.lat || it.num) ? '<i class="cs">Chương ' + esc(it.lat || it.num) + '</i>' : '') + '</div>' + (it.panel && it.lats && it.lats.length ? '<div class="lt">' + it.lats.map(x => '<div><b>' + esc(x.n) + '</b><span>' + esc(x.d) + '</span></div>').join('') + '</div>' : '') + '</a>';
  function pump() { main.querySelectorAll('[data-cv]').forEach(e => { const u = e.dataset.cv; e.removeAttribute('data-cv'); if (u) e.style.backgroundImage = 'url("' + A.img(u) + '")'; }); }
  function head(t, back) { $('#m-title').textContent = t; $('#m-back').hidden = !back; document.body.classList.remove('rd', 'npg'); if (M.rbar) M.rbar.hide(); T.apply(false); M.music.refresh(); }
  const ctx = { main, head, nav, toast };
  function nav(t) { document.querySelectorAll('#m-nav a').forEach(a => a.classList.toggle('on', a.dataset.t === t)); }
  // 3.2.3: tải lần lượt hết các trang danh sách (tối đa mp trang), vẽ dần; dừng khi đổi màn hình (my !== tok)
  async function all(my, fn, put, mp) { for (let pg = 0; pg < mp; pg++) { const r = await fn(pg); if (my !== tok) return false; put(r, pg); if (!r.more) break; } return true; }
  const fail = e => '<div class="err">' + esc(e.message || e) + '</div>';

  async function home() {
    head('Khám phá'); nav('home'); const my = ++tok; const rc = S.recent().slice(0, 12);
    main.innerHTML = (rc.length ? '<h2>Đang đọc</h2><div class="row">' + rc.map(cardH).join('') + '</div>' : '') + '<h2>Cập nhật gần đây</h2><div class="grid" id="g"></div><div id="st" class="mut">Đang tải...</div>';
    pump();
    all(my, A.recent, r => { $('#g').insertAdjacentHTML('beforeend', r.items.map(cardH).join('')); pump(); }, 40).then(ok => { if (ok) $('#st').textContent = ''; }).catch(e => { if (my === tok) { const g = $('#g'); $('#st').outerHTML = g && g.children.length ? '<div class="mut">Chưa tải hết danh sách: ' + esc(e.message || e) + '</div>' : fail(e); } });
  }
  function search(q) {
    head('Tìm truyện'); nav('s'); const my = ++tok;
    main.innerHTML = '<div class="srch"><input id="q" type="search" placeholder="Tên truyện" value="' + esc(q || '') + '" autocomplete="off"><button class="pri" id="go" title="Tìm">Tìm</button></div><div class="grid" id="g" style="margin-top:12px"></div><div id="st" class="mut"></div>';
    const go = async () => {
      const v = $('#q').value.trim(); if (!v) return; $('#g').innerHTML = ''; $('#st').textContent = 'Đang tìm...';
      try { const r = await A.search(v, 0); if (my !== tok) return; $('#g').innerHTML = r.items.map(cardH).join(''); pump(); $('#st').textContent = r.items.length ? '' : 'Không thấy truyện nào'; }
      catch (e) { if (my === tok) $('#st').outerHTML = '<div id="st">' + fail(e) + '</div>'; }
    };
    $('#go').onclick = go; $('#q').onkeydown = e => { if (e.key === 'Enter') go(); }; if (q) go(); else $('#q').focus();
  }
  function lib() {
    head('Theo dõi'); nav('lib'); const my = ++tok, on = !!M.login.token();
    main.innerHTML = on ? '<div class="grid" id="wg"></div><div id="ws" class="mut">Đang tải...</div>' : '<p class="mut">Đăng nhập website ở Cài đặt (dán mã từ app máy tính) để xem danh sách theo dõi của tài khoản.</p>';
    if (!on) return; let n = 0;
    all(my, A.follows, r => { n += r.items.length; $('#wg').insertAdjacentHTML('beforeend', r.items.map(cardH).join('')); pump(); }, 40).then(ok => { if (ok) $('#ws').textContent = n ? '' : 'Tài khoản chưa theo dõi truyện nào'; }).catch(e => { if (my === tok) $('#ws').outerHTML = n ? '<div class="mut">Chưa tải hết danh sách: ' + esc(e.message || e) + '</div>' : fail(e); });
  }
  async function detail(slug) {
    head('Truyện', true); nav(''); const my = ++tok; main.innerHTML = '<div class="mut">Đang tải...</div>';
    try {
      const [d, chs] = await Promise.all([A.raw(slug), A.chapters(slug)]); if (my !== tok) return;
      const it = { id: slug, title: d.title, cover: d.cover }, hs = S.hist()[slug], rd = new Set((hs && hs.read) || []);
      const last = hs && chs.find(c => c.num === hs.num), nx = last ? chs[chs.indexOf(last) + 1] || last : chs[0];
      $('#m-title').textContent = d.title;
      main.innerHTML = '<div class="det"><div class="dh"><div class="cv" data-cv="' + esc(d.cover) + '"></div><div><h1>' + esc(d.title) + '</h1><div class="mut">' + esc([d.author, d.status].filter(Boolean).join(' · ')) + '</div><div class="tags">' + d.tags.map(t => '<i>' + esc(t) + '</i>').join('') + '</div></div></div>' +
        '<div><div class="acts"><button class="pri" id="rd" title="Đọc chương tiếp theo">' + (hs ? 'Đọc tiếp' : 'Đọc từ đầu') + '</button><button id="fv" title="Thêm hoặc bỏ khỏi danh sách theo dõi">' + (S.isFav(slug) ? 'Đã theo dõi' : 'Theo dõi') + '</button></div><p class="desc">' + esc(d.desc) + '</p></div>' +
        '<div><h2>' + chs.length + ' chương</h2><div class="chs">' + chs.slice().reverse().map(c => '<a href="#/r/' + esc(slug) + '/' + esc(c.num) + '" class="' + (rd.has(c.num) ? 'rd' : '') + (hs && hs.num === c.num ? ' cur' : '') + '">Chương ' + esc(c.num) + (c.title ? ' · ' + esc(c.title) : '') + '</a>').join('') + '</div></div><div class="cmt"><h2>Bình luận</h2><div class="cml"></div></div></div>'; pump(); loadCmt(main.querySelector('.cml'), slug, '');
      $('#rd').onclick = () => { if (nx) location.hash = '#/r/' + slug + '/' + nx.num; };
      $('#fv').onclick = e => { const on = S.toggleFav(it); e.target.textContent = on ? 'Đã theo dõi' : 'Theo dõi'; if (M.login.token()) A.setFollow(slug, on).then(r => { if (r !== 'same') toast('Đã cập nhật Theo dõi lên website'); }).catch(x => toast('Chưa cập nhật được lên website: ' + (x.message || x))); };
    } catch (e) { if (my === tok) main.innerHTML = fail(e); }
  }
  const loadCmt = (el, slug, n) => M.cmt.load(el, slug, n);   // 3.2.4: bình luận nằm ở m_cmt.js
  async function reader(slug, num) {
    head('Chương ' + num, true); nav(''); document.body.classList.add('rd'); T.apply(true); const my = ++tok;
    main.innerHTML = '<div class="rbar" id="rb"></div><div class="rdr" id="rdr"></div><div id="rst" class="mut rst">Đang tải chương...</div>';
    let d, chs; try { [d, chs] = await Promise.all([A.raw(slug), A.chapters(slug)]); } catch (e) { if (my === tok) main.innerHTML = fail(e); return; } if (my !== tok) return;
    const it = { id: slug, title: d.title, cover: d.cover }, rdr = $('#rdr'), rst = $('#rst'), i0 = chs.findIndex(c => c.num === num); let nxt = null, busy = false, bad = false;
    if (chs[i0 - 1]) { $('#rb').innerHTML = '<button title="Quay lại chương trước">Chương trước</button>'; $('#rb button').onclick = () => location.replace('#/r/' + slug + '/' + chs[i0 - 1].num); }
    async function load(n, first) {
      busy = true; rst.className = 'mut rst'; rst.textContent = 'Đang tải chương ' + n + '...';
      try {
        const pg = await A.pages(slug, n); if (my !== tok) return;
        S.markRead(it, n); if (M.sync) M.sync.soon(); if (M.login.token()) A.track(slug, n).catch(() => {}); $('#m-title').textContent = d.title + ' · Chương ' + n; history.replaceState(history.state, '', '#/r/' + encodeURIComponent(slug) + '/' + encodeURIComponent(n));
        const box = document.createElement('section'); box.innerHTML = '<div class="chh">Chương ' + esc(n) + '</div>' + pg.map((u, k) => '<img loading="lazy" alt="Trang ' + (k + 1) + '" src="' + A.img(u) + '">').join('') + '<div class="cmt"><h2>Bình luận</h2><div class="cml"></div></div>';
        rdr.appendChild(box); if (first) scrollTo(0, 0); loadCmt(box.querySelector('.cml'), slug, n);
        const k = chs.findIndex(c => c.num === n); nxt = chs[k + 1] ? chs[k + 1].num : null; rst.textContent = nxt ? '' : 'Đã hết chương.';
      } catch (e) {
        if (my === tok) { bad = true; rst.className = 'rst'; rst.innerHTML = fail(e) + '<button id="rr" title="Tải lại chương này">Thử lại</button>'; $('#rr').onclick = () => { bad = false; load(n, false); }; }
      }
      busy = false; if (my === tok && nxt && !bad) { ob.unobserve(rst); ob.observe(rst); }
    }
    const ob = new IntersectionObserver(es => { if (my !== tok) { ob.disconnect(); return; } if (es[0].isIntersecting && !busy && !bad && nxt) load(nxt, false); }, { rootMargin: '900px 0px' });
    ob.observe(rst); load(num, true);
  }
  const seg = (id, v) => '<div class="seg" id="' + id + '"><button data-v="white" class="' + (v === 'white' ? 'on' : '') + '" title="Giao diện trắng">Trắng</button><button data-v="mica" class="' + (v === 'mica' ? 'on' : '') + '" title="Giao diện Mica trong">Mica trong</button></div>';
  function settings() {
    head('Cài đặt'); nav('set'); tok++;
    main.innerHTML = '<h2>Giao diện app</h2>' + seg('th-app', T.app()) + '<h2>Giao diện trang đọc</h2>' + seg('th-rd', T.reader()) + '<h2>Đăng nhập website</h2><p class="mut" id="lg-st"></p><textarea id="lg-code" rows="3" placeholder="Dán mã từ app máy tính (Cài đặt > COMIC > Nguồn & tài khoản > Tạo mã)" autocomplete="off"></textarea><div class="acts"><button class="pri" id="lg-ok" title="Dùng mã đã dán để đăng nhập website trên máy này">Nhập mã</button><button id="lg-out" title="Xóa đăng nhập khỏi máy này">Đăng xuất</button></div><h2>Sao lưu theo dõi và lịch sử</h2><p class="mut">Chuyển dữ liệu giữa điện thoại và máy tính bảng bằng file.</p><div class="acts"><button id="ex" title="Lưu theo dõi và lịch sử ra file">Xuất file</button><button id="im" title="Nạp file đã xuất">Nhập file</button><button id="ch" title="Xóa lịch sử đọc trên máy này">Xóa lịch sử đọc</button></div><input type="file" id="fi" accept=".json,application/json" hidden>' + (M.base ? '' : '<p class="mut">Cài đặt cho màn hình chính: mở menu trình duyệt, chọn Cài đặt ứng dụng / Thêm vào màn hình chính.</p>');
    [['th-app', 'app'], ['th-rd', 'reader']].forEach(([id, w]) => $('#' + id).onclick = e => { const b = e.target.closest('button'); if (!b) return; T.set(w, b.dataset.v); T.apply(false); $('#' + id).querySelectorAll('button').forEach(x => x.classList.toggle('on', x === b)); });
    const lg = () => { $('#lg-st').textContent = M.login.status(); }; lg();
    $('#lg-ok').onclick = () => { try { M.login.set($('#lg-code').value); $('#lg-code').value = ''; lg(); toast('Đã đăng nhập'); } catch (x) { toast(x.message); } };
    $('#lg-out').onclick = () => { M.login.clear(); lg(); toast('Đã đăng xuất'); };
    $('#ex').onclick = () => { const a = document.createElement('a'); a.href = URL.createObjectURL(new Blob([S.exportAll()], { type: 'application/json' })); a.download = 'justk_mobile.json'; a.click(); };
    $('#im').onclick = () => $('#fi').click();
    $('#fi').onchange = async e => { try { S.importAll(await e.target.files[0].text()); toast('Đã nhập xong'); } catch (x) { toast(x.message); } };
    $('#ch').onclick = () => { if (confirm('Xóa lịch sử đọc trên máy này?')) { S.clearHist(); toast('Đã xóa'); } };
  }
  function route() {
    const p = decodeURIComponent(location.hash.slice(1) || '/').split('/').filter(Boolean);
    if (!p.length) return home(); if (p[0] === 's') return search(p[1]); if (p[0] === 'f' || p[0] === 'lib') return lib(); if (p[0] === 'm') return M.music.lib(ctx); if (p[0] === 'np') return M.music.np(ctx); if (p[0] === 'set') return settings();
    if (p[0] === 'c' && p[1]) return detail(p[1]); if (p[0] === 'r' && p[1] && p[2]) return reader(p[1], p[2]); home();
  }
  $('#m-back').onclick = () => { if (history.length > 1) history.back(); else location.hash = '#/'; };
  M.onSync = () => { if (!/^#\/r\//.test(location.hash)) route(); };   // 3.2.2: có lịch sử mới từ kho dùng chung thì vẽ lại (không vẽ lại khi đang đọc)
  // 3.2.5: nút Back điện thoại: trang con (truyện, đọc, tìm, Đang phát) lùi về trang trước; tab chính (Theo dõi, Thư viện, Cài đặt) lùi về Khám phá; Khám phá mới thoát app
  const isHome = h => /^#?\/?$/.test(h), isTop = h => isHome(h) || /^#\/(f|lib|m|set)$/.test(h); let fromHome = false;
  if (!(history.state && history.state.jk)) { const h = location.hash; if (isHome(h)) history.replaceState({ jk: 1 }, '', location.href); else { history.replaceState({ jk: 1 }, '', '#/'); history.pushState({ jk: 1 }, '', h); } }
  document.addEventListener('click', e => {
    const a = e.target.closest('a[href^="#/"]'); if (!a) return; const h = a.getAttribute('href'), c = location.hash;
    if (!isTop(h)) return; if (isHome(c)) { fromHome = !isHome(h); return; }
    if (!isTop(c)) { fromHome = false; return; }
    e.preventDefault(); if (h === c) return; if (isHome(h) && fromHome) history.back(); else location.replace(h);
  }, true);
  addEventListener('hashchange', route); route();
  if (!M.base && 'serviceWorker' in navigator) navigator.serviceWorker.register('/sw.js').catch(() => {});
})(window.JKM);

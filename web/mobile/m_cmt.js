/* Thuộc: MOBILE (bình luận). Làm: vẽ bình luận của truyện hoặc của chương (trang truyện, cuối mỗi chương ở trang đọc), gửi bình luận, trả lời, thả cảm xúc 5 emoji như PC. Không làm: gọi website (m_api.js), điều hướng và vẽ trang (m_app.js). */
window.JKM = window.JKM || {};
(function (M) {
  const A = M.api;
  const esc = s => String(s == null ? '' : s).replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
  const RE = [['LIKE', '👍', 'Thích'], ['CARE', '🥰', 'Thương thương'], ['HAHA', '😆', 'Haha'], ['SAD', '😢', 'Buồn'], ['ANGRY', '😡', 'Giận']];   // người dùng quyết định (ngoại lệ B4): 5 emoji cảm xúc bình luận như PC
  const em = k => RE.find(r => r[0] === k);
  const rxh = o => RE.filter(r => o.rx && o.rx[r[0]] > 0).map(r => r[1] + ' ' + o.rx[r[0]]).join(' · ');
  const box = (cls, ph, ok, tip) => '<div class="' + cls + '"><textarea rows="2" maxlength="500" placeholder="' + ph + '"></textarea><div class="acts"><button class="pri" data-a="send" title="' + tip + '">' + ok + '</button><span class="cx-st"></span></div></div>';
  function one(c, kid, on) {
    const act = on && c.id && !/^me/.test(c.id) ? '<div class="cx-a"><button data-a="reply" title="Trả lời bình luận này">Trả lời</button><button data-a="react" title="Thả cảm xúc; bấm lại cùng cảm xúc để gỡ">' + (c.my && em(c.my) ? em(c.my)[1] + ' ' + em(c.my)[2] : 'Cảm xúc') + '</button><span class="cx-pk" hidden>' + RE.map(r => '<button data-a="re" data-t="' + r[0] + '" title="Thả cảm xúc ' + r[2] + '">' + r[1] + '</button>').join('') + '</span><span class="cx-as"></span></div>' : '';
    return '<div class="cm' + (kid ? ' kid' : '') + '" data-id="' + esc(c.id) + '"><b>' + esc(c.name) + '</b> <i>' + esc(c.time) + '</i><p>' + esc(c.text) + '</p><div class="cx-rx">' + rxh(c) + '</div>' + act + (c.kids || []).map(k => one(k, true, on)).join('') + '</div>';
  }
  function load(el, slug, n) {
    const on = !!(M.login && M.login.token()), st = { items: [], pg: 0 };
    const find = id => { for (const c of st.items) { if (c.id === id) return c; for (const k of c.kids || []) if (k.id === id) return k; } return null; };
    el.innerHTML = (on ? box('cx-in', 'Viết bình luận (5 - 500 ký tự)', 'Gửi', 'Gửi bình luận lên website') : '<p class="mut">Đăng nhập website ở Cài đặt để bình luận và thả cảm xúc.</p>') + '<div class="cx-l"><div class="mut">Đang tải bình luận...</div></div><div class="cx-f"></div>';
    const lst = () => el.querySelector('.cx-l'), foot = () => el.querySelector('.cx-f');
    const go = async () => {
      foot().innerHTML = '';
      try {
        const r = await A.comments(slug, n, st.pg); if (!el.isConnected) return;
        const have = new Set(st.items.map(x => x.id)), add = r.items.filter(x => !have.has(x.id)); st.items = st.items.concat(add);
        if (!st.pg) lst().innerHTML = ''; lst().insertAdjacentHTML('beforeend', add.map(c => one(c, false, on)).join(''));
        if (!st.items.length) lst().innerHTML = '<div class="mut">Chưa có bình luận.</div>';
        st.pg++; if (r.more && add.length) { foot().innerHTML = '<button title="Tải thêm bình luận">Xem thêm bình luận</button>'; foot().firstChild.onclick = go; }
      } catch (e) { if (!el.isConnected) return; if (st.pg) foot().innerHTML = '<div class="err">' + esc(e.message || e) + '</div>'; else lst().innerHTML = '<div class="err">' + esc(e.message || e) + '</div>'; }
    };
    async function send(b) {
      const wrap = b.closest('.cx-in,.cx-rb'), ta = wrap.querySelector('textarea'), sm = wrap.querySelector('.cx-st'), it = wrap.closest('.cm');
      if (wrap._busy) return; const t = ta.value.trim(); if (t.length < 5) { sm.textContent = 'Bình luận cần ít nhất 5 ký tự.'; return; }
      const root = it ? (it.classList.contains('kid') ? it.parentNode.closest('.cm') : it) : null, tag = it ? it.dataset.id : '', parent = root ? root.dataset.id : '';
      wrap._busy = true; b.disabled = true; sm.textContent = 'Đang gửi…';
      try {
        const r = await A.sendComment(slug, n, t, parent, tag); if (!wrap.isConnected) return; b.disabled = false; wrap._busy = false;
        if (!r.posted) { sm.textContent = r.msg; return; }
        const nm = it ? ((it.querySelector(':scope > b') || {}).textContent || '') : '', c = { id: 'me' + Date.now(), name: 'Bạn', time: 'Vừa xong', text: (nm ? '#' + nm + ' ' : '') + t, kids: [], rx: {} };
        if (root) { const p = find(parent); if (p) (p.kids = p.kids || []).push(c); root.insertAdjacentHTML('beforeend', one(c, true, on)); wrap.remove(); }
        else { st.items.unshift(c); const l = lst(); if (!st.items.length || l.firstChild && !l.firstChild.classList.contains('cm')) l.innerHTML = ''; l.insertAdjacentHTML('afterbegin', one(c, false, on)); ta.value = ''; sm.textContent = r.msg || 'Đã gửi bình luận.'; }
      } catch (e) { if (wrap.isConnected) { b.disabled = false; wrap._busy = false; sm.textContent = e.message || String(e); } }
    }
    async function react(b) {
      const it = b.closest('.cm'), root = it.classList.contains('kid') ? it.parentNode.closest('.cm') : it, bar = b.closest('.cx-a'), as = bar.querySelector('.cx-as'), ty = b.dataset.t;
      if (it._busy) return; const ix = it.classList.contains('kid') ? Array.from(root.querySelectorAll('.cm.kid')).indexOf(it) + 1 : 0; it._busy = true; as.textContent = 'Đang gửi…';
      try {
        const s = await A.react(root.dataset.id, ix, ty); it._busy = false; if (!it.isConnected) return; bar.querySelector('.cx-pk').hidden = true;
        const o = find(it.dataset.id); if (o) {
          const rx = o.rx = o.rx || {}, dec = k => { rx[k] = Math.max(0, (rx[k] || 0) - 1); };   // loại đã thả trước phiên này không biết được, nên chỉ trừ khi đã biết
          if (s === '02') { dec(ty); if (o.my === ty) o.my = ''; } else { if (o.my && o.my !== ty) dec(o.my); if (o.my !== ty) rx[ty] = (rx[ty] || 0) + 1; o.my = ty; }
          it.querySelector(':scope > .cx-rx').textContent = rxh(o); bar.querySelector('[data-a="react"]').textContent = o.my && em(o.my) ? em(o.my)[1] + ' ' + em(o.my)[2] : 'Cảm xúc';
        }
        as.textContent = s === '02' ? 'Đã gỡ cảm xúc.' : 'Đã thả cảm xúc ' + (em(ty) ? em(ty)[1] : '') + '.';
      } catch (e) { it._busy = false; if (it.isConnected) as.textContent = e.message || String(e); }
    }
    el.onclick = e => {
      const b = e.target.closest('button'); if (!b || b.disabled) return; const a = b.dataset.a; if (!a) return;
      if (a === 'send') send(b);
      else if (a === 'reply') { const it = b.closest('.cm'), old = it.querySelector(':scope > .cx-rb'); if (old) { old.remove(); return; } b.closest('.cx-a').insertAdjacentHTML('afterend', box('cx-rb', 'Trả lời (5 - 500 ký tự)', 'Gửi trả lời', 'Gửi trả lời lên website')); it.querySelector(':scope > .cx-rb textarea').focus(); }
      else if (a === 'react') { const pk = b.parentNode.querySelector('.cx-pk'); pk.hidden = !pk.hidden; }
      else if (a === 're') react(b);
    };
    go();
  }
  M.cmt = { load };
})(window.JKM);

/* Thuộc: MOBILE (máy chủ trung gian Cloudflare Worker, miễn phí). Làm: phát giao diện web/mobile, chuyển yêu cầu tới website goctruyentranh (/api/p) và tải ảnh có Referer (/img). Làm thêm (3.2.2): kho lịch sử đọc dùng chung /api/hist (KV, khóa theo tài khoản trong mã đăng nhập). Không làm: lưu dữ liệu khác của người dùng. File worker.js do tools/build_mobile_worker.py ghép từ file này và web/mobile/*, không sửa tay. */
const HOSTS = ["https://goctruyentranhvui41.com", "https://goctruyentranhvui31.com", "https://goctruyentranhvui30.com", "https://goctruyentranhvui24.com"];
const UA = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0 Safari/537.36";
let okHost = null;
const b64 = s => Uint8Array.from(atob(s), c => c.charCodeAt(0));

const call = (h, path, post, ck, au) => fetch(h + path, { method: post == null ? "GET" : "POST", body: post, headers: { "User-Agent": UA, "Accept": "application/json, text/html, */*", "Accept-Language": "vi,en;q=0.8", "Referer": h + "/", ...(ck ? { "Cookie": ck } : {}), ...(au ? { "Authorization": "Bearer " + au } : {}), ...(post == null ? {} : { "Origin": h, "Content-Type": "application/x-www-form-urlencoded; charset=UTF-8", "X-Requested-With": "XMLHttpRequest" }) } });
function mergeCk(ck, r) {
  const m = new Map();
  for (const p of (ck || "").split("; ")) { const i = p.indexOf("="); if (i > 0) m.set(p.slice(0, i), p.slice(i + 1)); }
  for (const c of (r.headers.getSetCookie ? r.headers.getSetCookie() : [])) { const p = c.split(";")[0], i = p.indexOf("="); if (i > 0) m.set(p.slice(0, i).trim(), p.slice(i + 1).trim()); }
  return [...m].map(([k, v]) => k + "=" + v).join("; ");
}

async function proxy(req, url) {
  const path = url.searchParams.get("path") || "";
  if (!path.startsWith("/") || path.startsWith("//") || path.length > 800) return new Response("Đường dẫn không hợp lệ", { status: 400 });
  const post = req.method === "POST" ? await req.text() : null;
  const xh = req.headers.get("x-ck-host") || "", xck = req.headers.get("x-ck") || "", xa = req.headers.get("x-auth") || "", au = /^eyJ[\w-]+\.[\w-]+\.[\w-]*$/.test(xa) && xa.length < 4000 ? xa : "";
  const order = [okHost, ...HOSTS].filter((h, i, a) => h && a.indexOf(h) === i), errs = [];
  for (const h of order) {
    try {
      let ck = xh === h ? xck : "", fresh = !ck;
      for (let n = 0; n < 2; n++) {
        if (!ck) { const w = await call(h, "/", null, ""); ck = mergeCk("", w); await w.text(); fresh = true; }
        const r = await call(h, path, post, ck, au); ck = mergeCk(ck, r); const t = await r.text();
        if (r.ok && /hết hạn/.test(t.slice(0, 400)) && !fresh) { ck = ""; continue; }
        if (r.ok) {
          okHost = h; const hd = { "content-type": "text/plain; charset=utf-8", "x-host": h, "cache-control": "no-store" };
          if (ck && ck.length < 3000 && !/[^\x20-\x7e]/.test(ck)) hd["x-ck"] = ck;
          return new Response(t, { headers: hd });
        }
        errs.push(h.replace("https://goctruyentranh", "") + ": " + r.status); break;
      }
    } catch (e) { errs.push(h.replace("https://goctruyentranh", "") + ": mạng lỗi"); }
  }
  return new Response("Không kết nối được website (" + errs.join("; ") + ")", { status: 502 });
}

async function hvn(req, url) { // v0.8.56: thử 2 tên miền + header giống Chrome; báo rõ lý do khi bị chặn
  const path = url.searchParams.get("path") || "";
  if (!path.startsWith("/") || path.startsWith("//") || path.length > 800) return new Response("Đường dẫn không hợp lệ", { status: 400 });
  const H = { "User-Agent": UA, "Accept": "text/html,application/xhtml+xml,application/xml;q=0.9,image/avif,image/webp,*/*;q=0.8", "Accept-Language": "vi-VN,vi;q=0.9,en;q=0.8", "Referer": "https://www.hentaivnx.com/", "Sec-Fetch-Dest": "document", "Sec-Fetch-Mode": "navigate", "Sec-Fetch-Site": "same-origin", "Upgrade-Insecure-Requests": "1", "sec-ch-ua": '"Chromium";v="124", "Google Chrome";v="124"', "sec-ch-ua-mobile": "?0", "sec-ch-ua-platform": '"Windows"' };
  let why = "";
  for (const h of ["https://www.hentaivnx.com", "https://hentaivnx.com"]) {
    try {
      const r = await fetch(h + path, { headers: H, redirect: "follow" });
      const t = await r.text();
      if (/Just a moment|cf-chl|challenge-platform|Attention Required/i.test(t.slice(0, 6000)) && !t.includes("<figure")) { why = "Cloudflare thử thách (mã " + r.status + ")"; continue; }
      if (!r.ok && !t.includes("<figure")) { why = "mã " + r.status; continue; }
      return new Response(t, { headers: { "content-type": "text/plain; charset=utf-8", "cache-control": "no-store" } });
    } catch (e) { why = "mạng lỗi"; }
  }
  return new Response("HentaiVN chặn Worker: " + why, { status: 502 });
}

async function image(url) {
  let u; try { u = new URL(url.searchParams.get("u") || ""); } catch (e) { return new Response("Ảnh không hợp lệ", { status: 400 }); }
  if (u.protocol !== "https:" || /^(localhost|\d+\.\d+\.\d+\.\d+|\[)/.test(u.hostname)) return new Response("Ảnh không hợp lệ", { status: 400 });
  const r = await fetch(u.href, { headers: { "User-Agent": UA, "Referer": url.searchParams.get("h") === "hvn" ? "https://www.hentaivnx.com/" : (okHost || HOSTS[0]) + "/", "Accept": "image/avif,image/webp,image/*,*/*;q=0.8" } });
  const ct = (r.headers.get("content-type") || "").toLowerCase();
  if (!r.ok || !ct.startsWith("image/")) return new Response("Không tải được ảnh", { status: 502 });
  return new Response(r.body, { headers: { "content-type": ct, "cache-control": "public, max-age=86400" } });
}

// 3.1.19: app Android (Capacitor) mở trang từ https://localhost nên cần CORS cho /api/p và /img; chỉ cho đúng các nguồn này.
const ORIGINS = ["https://localhost", "http://localhost", "capacitor://localhost"];
function cors(req, r) {
  const o = req.headers.get("Origin"); if (!ORIGINS.includes(o)) return r;
  const h = new Headers(r.headers); h.set("Access-Control-Allow-Origin", o); h.set("Access-Control-Expose-Headers", "x-host, x-ck"); h.set("Vary", "Origin");
  return new Response(r.body, { status: r.status, headers: h });
}

// 3.2.2: kho lịch sử đọc dùng chung (KV binding HIST). Khóa = băm SHA-256 của định danh trong mã đăng nhập (sub / id / email...); Chưa xác minh chữ ký mã (chỉ kiểm tra dạng và hạn).
const SKIP = ["exp", "iat", "nbf", "jti", "iss", "aud"], N = (v, m) => String(v == null ? "" : v).slice(0, m);
async function hkey(au) {
  let p; try { const t = au.split(".")[1].replace(/-/g, "+").replace(/_/g, "/"); p = JSON.parse(new TextDecoder().decode(b64(t + "=".repeat((4 - t.length % 4) % 4)))); } catch (e) { return null; }
  if (!p || typeof p !== "object" || (p.exp && p.exp * 1000 < Date.now())) return null;
  let id = p.sub || p.id || p.userId || p.uid || p.email; if (!id) { const o = {}; for (const k of Object.keys(p).sort()) if (!SKIP.includes(k)) o[k] = p[k]; id = JSON.stringify(o); if (id === "{}") return null; }
  const d = await crypto.subtle.digest("SHA-256", new TextEncoder().encode("justk-hist|" + id));
  return "h:" + [...new Uint8Array(d)].map(x => x.toString(16).padStart(2, "0")).join("");
}
const ms = t => { t = Number(t) || 0; return t > 0 && t < 1e11 ? t * 1000 : t; };
function clean(o) {
  if (!o || typeof o !== "object" || !o.id) return null;
  const rn = (Array.isArray(o.rn) ? o.rn : []).map(x => N(x, 20)).filter(Boolean).slice(-1500);
  return { id: N(o.id, 120), title: N(o.title, 300), cover: N(o.cover, 400), src: N(o.src || "goctruyentranh", 20), num: N(o.num, 20), ts: ms(o.ts), rn };
}
function merge(a, b, clr) {
  const out = {};
  for (const src of [a || {}, b || {}]) for (const k of Object.keys(src)) {
    const n = clean(src[k]); if (!n || n.ts <= clr) continue; const e = out[n.id];
    if (!e) { out[n.id] = n; continue; }
    const rn = [...new Set([...e.rn, ...n.rn])].slice(-1500), w = n.ts > e.ts ? n : e;
    out[n.id] = { ...w, title: w.title || e.title || n.title, cover: w.cover || e.cover || n.cover, rn };
  }
  const ks = Object.keys(out).sort((x, y) => out[y].ts - out[x].ts).slice(0, 200), r = {}; for (const k of ks) r[k] = out[k]; return r;
}
async function hist(req, env) {
  const J = (o, s) => new Response(JSON.stringify(o), { status: s || 200, headers: { "content-type": "application/json; charset=utf-8", "cache-control": "no-store" } });
  if (!env || !env.HIST) return J({ ok: false, error: "Chưa bật kho lịch sử (thiếu KV HIST)" }, 501);
  const xa = req.headers.get("x-auth") || "", key = /^eyJ[\w-]+\.[\w-]+\.[\w-]*$/.test(xa) && xa.length < 4000 ? await hkey(xa) : null;
  if (!key) return J({ ok: false, error: "Mã đăng nhập không hợp lệ hoặc đã hết hạn" }, 401);
  let d = {}; try { d = JSON.parse(await env.HIST.get(key) || "{}") || {}; } catch (e) { d = {}; }
  let clr = Number(d.clr) || 0, h = d.hist || {};
  if (req.method === "POST") {
    const t = await req.text(); if (t.length > 2000000) return J({ ok: false, error: "Dữ liệu quá lớn" }, 413);
    let b; try { b = JSON.parse(t); } catch (e) { return J({ ok: false, error: "Dữ liệu không đúng" }, 400); }
    clr = Math.max(clr, ms(b && b.clr)); h = merge(h, b && b.hist, clr);
    await env.HIST.put(key, JSON.stringify({ clr, hist: h }));
  } else h = merge(h, {}, clr);
  return J({ ok: true, clr, hist: h });
}

// 1.1.8: liên kết điện thoại MỘT lần. Khóa liên kết k (PC tự tạo, 24-64 ký tự a-z0-9) giữ mã đăng nhập mới nhất 90 ngày ("sess:"+k).
// POST ?k=K&s=1 (PC, im lặng): cập nhật mã đăng nhập mới. POST ?k=K: cập nhật + nhận mã 8 số (1 giờ, dùng 1 lần). GET ?c=: đổi 8 số lấy "K\nmã đăng nhập". GET ?k=K: điện thoại lấy mã đăng nhập mới nhất.
async function link(req, env) {
  const T = (s, c) => new Response(s, { status: c || 200, headers: { "content-type": "text/plain; charset=utf-8", "cache-control": "no-store" } });
  if (!env || !env.HIST) return T("Chưa bật kho (thiếu KV HIST)", 501);
  const q = new URL(req.url).searchParams, k = q.get("k") || "", okk = /^[a-z0-9]{24,64}$/.test(k);
  if (req.method === "POST") {
    const t = (await req.text()).trim();
    if (!/^eyJ[\w-]+\.[\w-]+\.[\w-]*$/.test(t) || t.length > 4000) return T("Mã đăng nhập không hợp lệ", 400);
    if (!okk) return T("Thiếu khóa liên kết", 400);
    await env.HIST.put("sess:" + k, t, { expirationTtl: 7776000 });
    if (q.get("s") === "1") return T("ok");
    const code = String(crypto.getRandomValues(new Uint32Array(1))[0] % 100000000).padStart(8, "0");
    await env.HIST.put("link:" + code, k, { expirationTtl: 3600 });
    return T(code);
  }
  if (okk) { const v = await env.HIST.get("sess:" + k); return v ? T(v) : T("Chưa có mã đăng nhập: mở app PC (đã đăng nhập website) rồi thử lại", 404); }
  const c = q.get("c") || "";
  if (!/^\d{8}$/.test(c)) return T("Mã gồm đúng 8 số", 400);
  const kk = await env.HIST.get("link:" + c);
  if (!kk) return T("Mã sai hoặc đã hết hạn (1 giờ): tạo mã mới trên PC", 404);
  await env.HIST.delete("link:" + c);
  const v = await env.HIST.get("sess:" + kk);
  return v ? T(kk + "\n" + v) : T("Mã đăng nhập đã mất: tạo mã mới trên PC", 404);
}

// 1.1.11: đồng bộ PC <-> điện thoại (không qua website): một khối JSON {fts, fol, unf, rd} theo khóa liên kết k. GET: lấy; POST: ghi (tối đa 1,5 MB, giữ 180 ngày).
async function dsync(req, env) {
  const T = (s, c) => new Response(s, { status: c || 200, headers: { "content-type": "text/plain; charset=utf-8", "cache-control": "no-store" } });
  if (!env || !env.HIST) return T("Chưa bật kho (thiếu KV HIST)", 501);
  const k = new URL(req.url).searchParams.get("k") || "";
  if (!/^[a-z0-9]{24,64}$/.test(k)) return T("Thiếu khóa liên kết", 400);
  if (req.method === "POST") {
    const t = await req.text();
    if (t.length > 1500000) return T("Dữ liệu quá lớn", 413);
    try { JSON.parse(t); } catch (e) { return T("Dữ liệu không đúng", 400); }
    await env.HIST.put("ds:" + k, t, { expirationTtl: 15552000 });
    return T("ok");
  }
  return T(await env.HIST.get("ds:" + k) || "{}");
}

// 1.1.15: danh mục nhạc PC -> điện thoại (tag + bìa nhỏ), một khối JSON theo khóa liên kết k. GET: lấy; POST: ghi (tối đa 20 MB, giữ 180 ngày).
async function cat(req, env) {
  const T = (s, c) => new Response(s, { status: c || 200, headers: { "content-type": "text/plain; charset=utf-8", "cache-control": "no-store" } });
  if (!env || !env.HIST) return T("Chưa bật kho (thiếu KV HIST)", 501);
  const k = new URL(req.url).searchParams.get("k") || "";
  if (!/^[a-z0-9]{24,64}$/.test(k)) return T("Thiếu khóa liên kết", 400);
  if (req.method === "POST") {
    const t = await req.text();
    if (t.length > 20000000) return T("Dữ liệu quá lớn", 413);
    if (t[0] !== "{") return T("Dữ liệu không đúng", 400);
    await env.HIST.put("cat:" + k, t, { expirationTtl: 15552000 });
    return T("ok");
  }
  return T(await env.HIST.get("cat:" + k) || "{}");
}

export default {
  async fetch(req, env) {
    const url = new URL(req.url), o = req.headers.get("Origin");
    if (req.method === "OPTIONS") return new Response(null, { status: 204, headers: { "Access-Control-Allow-Origin": ORIGINS.includes(o) ? o : "null", "Access-Control-Allow-Headers": "content-type, x-ck, x-ck-host, x-auth", "Access-Control-Allow-Methods": "GET, POST", "Access-Control-Max-Age": "86400", "Vary": "Origin" } });
    if (url.pathname === "/api/p") return cors(req, await proxy(req, url));
    if (url.pathname === "/api/h") return cors(req, await hvn(req, url));
    if (url.pathname === "/api/hist") return cors(req, await hist(req, env));
    if (url.pathname === "/api/link") return cors(req, await link(req, env));
    if (url.pathname === "/api/dsync") return cors(req, await dsync(req, env));
    if (url.pathname === "/api/cat") return cors(req, await cat(req, env));
    if (url.pathname === "/img") return cors(req, await image(url));
    const a = ASSETS[url.pathname === "/index.html" ? "/" : url.pathname];
    if (!a) return new Response("Không có trang này", { status: 404 });
    return new Response(a.b ? b64(a.b) : a.t, { headers: { "content-type": a.c, "cache-control": "no-cache" } });
  }
};

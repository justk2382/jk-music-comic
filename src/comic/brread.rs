//! Thuộc: COMIC > đọc dữ liệu trình duyệt thường. Làm: đọc localStorage `read_chapter` của website từ thư mục lưu trữ (LevelDB) của Chrome / Edge / Brave / Cốc Cốc (LevelDB) và Zen / Firefox / LibreWolf / Waterfox (SQLite) trên máy, CHỈ ĐỌC, không ghi, không thư viện mới (tự giải nén snappy). Không làm: đồng bộ (sync.rs), vẽ giao diện.
use serde_json::Value;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

fn roots() -> Vec<PathBuf> {
    let mut v = vec![];
    if let Ok(l) = std::env::var("LOCALAPPDATA") {
        let l = PathBuf::from(l);
        for p in ["Google/Chrome", "Microsoft/Edge", "BraveSoftware/Brave-Browser", "CocCoc/Browser", "Chromium"] { v.push(l.join(p).join("User Data")); }
    }
    v
}

fn varint(b: &[u8], p: &mut usize) -> Option<usize> {
    let (mut r, mut s) = (0usize, 0u32);
    loop {
        let x = *b.get(*p)?; *p += 1;
        r |= ((x & 0x7f) as usize) << s;
        if x & 0x80 == 0 { return Some(r); }
        s += 7; if s > 56 { return None; }
    }
}

fn snappy_copy(o: &mut Vec<u8>, off: usize, l: usize) -> Option<()> {
    if off == 0 || off > o.len() { return None; }
    for _ in 0..l { let b = o[o.len() - off]; o.push(b); }
    Some(())
}

fn snappy(s: &[u8]) -> Option<Vec<u8>> {
    let mut p = 0; let n = varint(s, &mut p)?;
    let mut o: Vec<u8> = Vec::with_capacity(n.min(1 << 24));
    while p < s.len() {
        let t = s[p]; p += 1;
        match t & 3 {
            0 => {
                let mut l = (t >> 2) as usize;
                if l >= 60 { let nb = l - 59; if p + nb > s.len() { return None; } l = 0; for i in 0..nb { l |= (s[p + i] as usize) << (8 * i); } p += nb; }
                l += 1; if p + l > s.len() { return None; }
                o.extend_from_slice(&s[p..p + l]); p += l;
            }
            1 => { if p >= s.len() { return None; } let l = 4 + ((t >> 2) & 7) as usize; let off = (((t >> 5) as usize) << 8) | s[p] as usize; p += 1; snappy_copy(&mut o, off, l)?; }
            2 => { if p + 2 > s.len() { return None; } let l = 1 + (t >> 2) as usize; let off = (s[p] as usize) | ((s[p + 1] as usize) << 8); p += 2; snappy_copy(&mut o, off, l)?; }
            _ => { if p + 4 > s.len() { return None; } let l = 1 + (t >> 2) as usize; let off = (s[p] as usize) | ((s[p + 1] as usize) << 8) | ((s[p + 2] as usize) << 16) | ((s[p + 3] as usize) << 24); p += 4; snappy_copy(&mut o, off, l)?; }
        }
    }
    if o.len() == n { Some(o) } else { None }
}

/// Mỗi mục tìm thấy: (số thứ tự ghi, giá trị hoặc None nếu đã xóa).
type Hit = (u64, Option<Vec<u8>>);

/// Tệp .log: các khối 32 KB, bản ghi = WriteBatch chưa nén.
fn read_log(b: &[u8], pre: &[u8], out: &mut Vec<Hit>) {
    let (mut pos, mut rec) = (0usize, Vec::<u8>::new());
    while pos + 7 <= b.len() {
        let left = 32768 - (pos % 32768);
        if left < 7 { pos += left; continue; }
        let len = (b[pos + 4] as usize) | ((b[pos + 5] as usize) << 8);
        let t = b[pos + 6]; pos += 7;
        if pos + len > b.len() { break; }
        let d = &b[pos..pos + len]; pos += len;
        match t {
            1 => { batch(d, pre, out); rec.clear(); }
            2 => { rec.clear(); rec.extend_from_slice(d); }
            3 => rec.extend_from_slice(d),
            4 => { rec.extend_from_slice(d); let r = std::mem::take(&mut rec); batch(&r, pre, out); }
            _ => {}
        }
    }
}

fn batch(d: &[u8], pre: &[u8], out: &mut Vec<Hit>) {
    if d.len() < 12 { return; }
    let mut sq = 0u64; for i in 0..8 { sq |= (d[i] as u64) << (8 * i); }
    let cnt = u32::from_le_bytes([d[8], d[9], d[10], d[11]]) as u64;
    let mut p = 12usize;
    for i in 0..cnt {
        let Some(&tag) = d.get(p) else { return }; p += 1;
        let Some(kl) = varint(d, &mut p) else { return };
        if p + kl > d.len() { return; }
        let key = &d[p..p + kl]; p += kl;
        let mut val: Option<&[u8]> = None;
        if tag == 1 { let Some(vl) = varint(d, &mut p) else { return }; if p + vl > d.len() { return; } val = Some(&d[p..p + vl]); p += vl; }
        if key.starts_with(pre) && is_name(&key[pre.len()..]) { out.push((sq + i, val.map(|v| v.to_vec()))); }
    }
}

/// Khóa có tên `read_chapter` (1 byte định dạng: 1 = Latin-1, 0 = UTF-16).
fn is_name(r: &[u8]) -> bool {
    let n = b"read_chapter";
    match r.first() {
        Some(1) => &r[1..] == n,
        Some(0) => r.len() == 1 + 2 * n.len() && n.iter().enumerate().all(|(i, c)| r[1 + 2 * i] == *c && r[2 + 2 * i] == 0),
        _ => false,
    }
}

/// Duyệt một khối bảng (đã giải nén): gọi f(khóa, giá trị) từng mục.
fn entries(d: &[u8], mut f: impl FnMut(&[u8], &[u8])) {
    if d.len() < 4 { return; }
    let nr = u32::from_le_bytes([d[d.len() - 4], d[d.len() - 3], d[d.len() - 2], d[d.len() - 1]]) as usize;
    let Some(end) = d.len().checked_sub(4 + 4 * nr) else { return };
    let (mut p, mut key) = (0usize, Vec::<u8>::new());
    while p < end {
        let (Some(sh), Some(ns), Some(vl)) = ({ let a = varint(d, &mut p); a }, varint(d, &mut p), varint(d, &mut p)) else { return };
        if sh > key.len() || p + ns + vl > end { return; }
        key.truncate(sh); key.extend_from_slice(&d[p..p + ns]); p += ns;
        f(&key, &d[p..p + vl]); p += vl;
    }
}

fn block(b: &[u8], o: usize, s: usize) -> Option<Vec<u8>> {
    if o.checked_add(s)?.checked_add(5)? > b.len() { return None; }
    match b[o + s] { 0 => Some(b[o..o + s].to_vec()), 1 => snappy(&b[o..o + s]), _ => None }
}

/// Tệp .ldb: bảng đã sắp xếp, khối nén snappy. Khóa trong bảng = khóa + 8 byte (số thứ tự << 8 | loại).
fn read_table(b: &[u8], pre: &[u8], out: &mut Vec<Hit>) {
    if b.len() < 48 { return; }
    let f = &b[b.len() - 48..];
    let mut p = 0;
    let (Some(_), Some(_), Some(io), Some(is)) = (varint(f, &mut p), varint(f, &mut p), varint(f, &mut p), varint(f, &mut p)) else { return };
    let Some(idx) = block(b, io, is) else { return };
    let mut handles: Vec<(usize, usize)> = vec![];
    entries(&idx, |_, v| { let mut q = 0; if let (Some(o), Some(s)) = (varint(v, &mut q), varint(v, &mut q)) { handles.push((o, s)); } });
    for (o, s) in handles {
        let Some(d) = block(b, o, s) else { continue };
        entries(&d, |k, v| {
            if k.len() < 8 + pre.len() || !k.starts_with(pre) { return; }
            let (uk, tg) = k.split_at(k.len() - 8);
            if !is_name(&uk[pre.len()..]) { return; }
            let mut t = 0u64; for i in 0..8 { t |= (tg[i] as u64) << (8 * i); }
            out.push((t >> 8, if t & 0xff == 1 { Some(v.to_vec()) } else { None }));
        });
    }
}

/// Giá trị localStorage: byte đầu 1 = Latin-1, 0 = UTF-16LE.
fn decode(v: &[u8]) -> Option<String> {
    match v.first()? {
        1 => Some(v[1..].iter().map(|&c| c as char).collect()),
        0 => { let u: Vec<u16> = v[1..].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect(); String::from_utf16(&u).ok() }
        _ => None,
    }
}

/// Giá trị MỚI NHẤT của `read_chapter` trong một thư mục leveldb.
fn newest(dir: &Path, pre: &[u8]) -> Option<String> {
    let mut hits: Vec<Hit> = vec![];
    for e in std::fs::read_dir(dir).ok()?.flatten() {
        let p = e.path();
        let ext = p.extension().and_then(|x| x.to_str()).unwrap_or("");
        if ext != "log" && ext != "ldb" { continue; }
        let Ok(b) = std::fs::read(&p) else { continue }; // đang bị khóa thì bỏ qua
        if ext == "log" { read_log(&b, pre, &mut hits); } else { read_table(&b, pre, &mut hits); }
    }
    let best = hits.into_iter().max_by_key(|h| h.0)?;
    decode(&best.1?)
}

// ---- Firefox / Zen / LibreWolf / Waterfox: localStorage nằm trong SQLite (storage/default/https+++host/ls/data.sqlite) ----

fn varint64(b: &[u8], p: &mut usize) -> Option<u64> {
    let mut r = 0u64;
    for i in 0..9 {
        let x = *b.get(*p)?; *p += 1;
        if i == 8 { return Some((r << 8) | x as u64); }
        r = (r << 7) | (x & 0x7f) as u64;
        if x & 0x80 == 0 { return Some(r); }
    }
    None
}

fn be(b: &[u8]) -> u64 { b.iter().fold(0u64, |a, &x| (a << 8) | x as u64) }

fn be16(b: &[u8], o: usize) -> Option<usize> { Some(u16::from_be_bytes([*b.get(o)?, *b.get(o + 1)?]) as usize) }

/// Một ô (hàng) của bảng `data`: nếu khóa = read_chapter thì trả giá trị đã giải nén.
fn lcell(pg: &[u8], co: usize, u: usize, ps: usize, db: &[u8]) -> Option<String> {
    let mut p = co;
    let pl = varint64(pg, &mut p)? as usize; varint64(pg, &mut p)?;
    let x = u.checked_sub(35)?;
    let local = if pl <= x { pl } else { let m = ((u - 12) * 32 / 255).checked_sub(23)?; let k = m + ((pl - m) % (u - 4)); if k <= x { k } else { m } };
    let mut pay = pg.get(p..p + local)?.to_vec();
    if pl > local {
        let mut np = be(pg.get(p + local..p + local + 4)?) as usize;
        while pay.len() < pl && np > 0 {
            let o = (np - 1) * ps; let op = db.get(o..o + ps)?;
            let take = (pl - pay.len()).min(u - 4);
            pay.extend_from_slice(&op[4..4 + take]); np = be(&op[0..4]) as usize;
        }
    }
    if pay.len() != pl { return None; }
    let (mut q, mut ty) = (0usize, Vec::<u64>::new());
    let hs = varint64(&pay, &mut q)? as usize;
    while q < hs { ty.push(varint64(&pay, &mut q)?); }
    let (mut off, mut cols): (usize, Vec<(u64, &[u8])>) = (hs, vec![]);
    for t in ty {
        let sz = match t { 0 | 8 | 9 => 0, 1 => 1, 2 => 2, 3 => 3, 4 => 4, 5 => 6, 6 | 7 => 8, n if n >= 12 => ((n - 12) / 2) as usize, _ => return None };
        cols.push((t, pay.get(off..off + sz)?)); off += sz;
    }
    if cols.len() < 6 || cols[0].1 != b"read_chapter" { return None; }
    let comp = if cols[3].0 == 9 { 1 } else { be(cols[3].1) };
    let v = if comp == 1 { snappy(cols[5].1)? } else { cols[5].1.to_vec() };
    Some(String::from_utf8_lossy(&v).into_owned())
}

/// Quét mọi trang lá bảng của data.sqlite (và -wal): trả các giá trị read_chapter tìm được (gộp bằng hợp, an toàn).
fn sqlite_values(db: &[u8], wal: &[u8]) -> Vec<String> {
    let mut out = vec![];
    if db.len() < 100 || &db[..15] != b"SQLite format 3" { return out; }
    let mut ps = be16(db, 16).unwrap_or(0); if ps == 1 { ps = 65536; }
    if ps < 512 { return out; }
    let u = ps - db[20] as usize;
    let mut pages: Vec<&[u8]> = db.chunks_exact(ps).collect();
    let mut o = 32usize;
    while o + 24 + ps <= wal.len() { pages.push(&wal[o + 24..o + 24 + ps]); o += 24 + ps; }
    for pg in pages {
        if pg[0] != 0x0d { continue; }
        let nc = be16(pg, 3).unwrap_or(0);
        for i in 0..nc {
            let Some(co) = be16(pg, 8 + 2 * i) else { break };
            if let Some(v) = lcell(pg, co, u, ps, db) { out.push(v); }
        }
    }
    out
}

fn firefox_texts(h: &str) -> Vec<String> {
    let mut v = vec![];
    let Ok(a) = std::env::var("APPDATA") else { return v };
    let a = PathBuf::from(a);
    for r in ["zen/Profiles", "Mozilla/Firefox/Profiles", "librewolf/Profiles", "Waterfox/Profiles"] {
        let Ok(rd) = std::fs::read_dir(a.join(r)) else { continue };
        for pf in rd.flatten() {
            let d = pf.path().join("storage").join("default").join(format!("https+++{h}")).join("ls");
            let Ok(db) = std::fs::read(d.join("data.sqlite")) else { continue };
            let wal = std::fs::read(d.join("data.sqlite-wal")).unwrap_or_default();
            v.extend(sqlite_values(&db, &wal));
        }
    }
    v
}

fn chromium_texts(pre: &[u8]) -> Vec<String> {
    let mut v = vec![];
    for r in roots() {
        let Ok(rd) = std::fs::read_dir(&r) else { continue };
        for pf in rd.flatten() { if let Some(t) = newest(&pf.path().join("Local Storage").join("leveldb"), pre) { v.push(t); } }
    }
    v
}

/// Gộp chương đã đọc của MỌI trình duyệt / hồ sơ trên máy (hợp các danh sách). None = không thấy dữ liệu nào.
pub fn read_chapter(host: &str) -> Option<Value> {
    let h = host.trim().trim_start_matches("https://").trim_start_matches("http://").trim_end_matches('/');
    let mut pre = format!("_https://{h}").into_bytes(); pre.push(0);
    let mut texts = chromium_texts(&pre);
    texts.extend(firefox_texts(h));
    let mut all: HashMap<String, Vec<String>> = HashMap::new();
    let mut found = false;
    for txt in texts {
        let Ok(Value::Object(o)) = serde_json::from_str::<Value>(&txt) else { continue };
        found = true;
        for (k, v) in o {
            let e = all.entry(k).or_default();
            for x in v.as_str().unwrap_or("").split(',') { let x = x.trim(); if !x.is_empty() && !e.iter().any(|n| n == x) { e.push(x.to_string()); } }
        }
    }
    if !found { return None; }
    Some(Value::Object(all.into_iter().map(|(k, v)| (k, Value::String(v.join(",")))).collect()))
}

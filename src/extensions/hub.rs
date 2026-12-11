//! Thuộc: Kho tiện ích. Làm: trạng thái chung (một bản duy nhất, khóa Mutex) + các thao tác chạy luồng nền: thêm / xóa / bật tắt / làm mới kho, cài, cập nhật, gỡ, kiểm tra toàn vẹn, nạp biểu tượng. Không làm: vẽ giao diện (ui/settings/ext_view.rs), chạy mã tiện ích.
//! Quy tắc: không I/O trên luồng giao diện (B3.6); chỉ vẽ lại khi xong việc (B3.1); lỗi hiện thành dòng trạng thái, không làm chết app.
use super::{model::{self, Entry, Registry}, net, store::{self, Installed, RepoRec, State}, ver};
use std::{collections::{HashMap, HashSet}, fs, sync::{atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering}, Mutex, MutexGuard, OnceLock}};

pub enum Icon { Loading, Ready(u32, u32, Vec<u8>), Done, Failed }

#[derive(Default)]
pub struct Inner {
    pub loaded: bool,
    pub ver: u64, // tăng mỗi khi dữ liệu kho đổi (giao diện dựa vào đó để dựng lại danh sách)
    pub st: State,
    pub regs: HashMap<String, Registry>,
    pub busy: HashSet<String>, // "repo:<url>", "ext:<id>", "all", "verify", "cfg"
    pub bad: HashSet<String>,  // id gói đã cài bị hỏng / mất file (kết quả kiểm tra gần nhất)
    pub icons: HashMap<String, Icon>,
    pub msg: String,
    pub msg_err: bool,
}

pub struct Hub { inner: Mutex<Inner>, pub done: AtomicU64, pub total: AtomicU64, started: AtomicBool, icon_jobs: AtomicUsize }
static HUB: OnceLock<Hub> = OnceLock::new();
pub fn hub() -> &'static Hub {
    HUB.get_or_init(|| Hub { inner: Mutex::new(Inner::default()), done: AtomicU64::new(0), total: AtomicU64::new(0), started: AtomicBool::new(false), icon_jobs: AtomicUsize::new(0) })
}
pub fn now() -> u64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) }

impl Hub {
    pub fn lock(&self) -> MutexGuard<'_, Inner> { self.inner.lock().unwrap_or_else(|e| e.into_inner()) }

    /// Nạp dữ liệu đã lưu ở luồng nền (gọi mỗi khung hình cũng được, chỉ chạy một lần).
    pub fn ensure_loaded(&self, ctx: &egui::Context) {
        if self.started.swap(true, Ordering::SeqCst) { return; }
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let (st, note) = store::load_state();
            let mut regs = HashMap::new();
            for r in &st.repos {
                if let Some(t) = store::load_registry(&r.url) { if let Ok(reg) = model::parse_registry(&t, &r.url) { regs.insert(r.url.clone(), reg); } }
            }
            store::clean_tmp();
            {
                let mut g = hub().lock();
                g.st = st; g.regs = regs; g.loaded = true; g.ver += 1;
                if let Some(n) = note { g.msg = n; g.msg_err = true; }
            }
            ctx.request_repaint();
        });
    }

    /// Xin nạp biểu tượng (luồng nền, tối đa 4 việc cùng lúc, cache đĩa).
    pub fn want_icon(&self, ctx: &egui::Context, url: &str) {
        if url.is_empty() || self.icon_jobs.load(Ordering::Relaxed) >= 4 { return; }
        { let mut g = self.lock(); if g.icons.contains_key(url) { return; } g.icons.insert(url.to_string(), Icon::Loading); }
        self.icon_jobs.fetch_add(1, Ordering::Relaxed);
        let (ctx, url) = (ctx.clone(), url.to_string());
        std::thread::spawn(move || {
            let r = load_icon(&url);
            let h = hub();
            h.icon_jobs.fetch_sub(1, Ordering::Relaxed);
            { let mut g = h.lock(); g.icons.insert(url, match r { Some((w, hh, px)) => Icon::Ready(w, hh, px), None => Icon::Failed }); }
            ctx.request_repaint();
        });
    }
}

fn load_icon(url: &str) -> Option<(u32, u32, Vec<u8>)> {
    let f = store::icon_file(url);
    let bytes = match fs::read(&f) {
        Ok(b) if !b.is_empty() => b,
        _ => { let b = net::fetch_bytes(url, net::MAX_ICON).ok()?; let _ = store::write_atomic(&f, &b); b }
    };
    let im = image::load_from_memory(&bytes).ok()?.thumbnail(64, 64).to_rgba8();
    Some((im.width(), im.height(), im.into_raw()))
}

fn set_msg(ok: bool, m: String) { let mut g = hub().lock(); g.msg = m; g.msg_err = !ok; }

/// Chạy một việc ở luồng nền theo khóa (cùng khóa đang chạy thì bỏ qua), xong thì hiện kết quả và vẽ lại.
fn spawn<F: FnOnce() -> Result<String, String> + Send + 'static>(ctx: &egui::Context, key: String, f: F) {
    { let mut g = hub().lock(); if !g.busy.insert(key.clone()) { return; } }
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or_else(|_| Err("Lỗi nội bộ khi xử lý (đã chặn, app vẫn chạy)".to_string()));
        { let mut g = hub().lock(); g.busy.remove(&key); g.msg_err = r.is_err(); g.msg = match r { Ok(m) => m, Err(e) => e }; }
        ctx.request_repaint();
    });
}

// ---------- Kho ----------
pub fn add_repo(ctx: &egui::Context, text: &str) {
    let url = match net::check_url(text) { Ok(u) => u.to_string(), Err(e) => { set_msg(false, e); ctx.request_repaint(); return; } };
    spawn(ctx, format!("repo:{}", url), move || {
        {
            let mut g = hub().lock();
            if g.st.repos.iter().any(|r| r.url == url) { return Err("Kho này đã có trong danh sách".into()); }
            g.st.repos.push(RepoRec { url: url.clone(), name: String::new(), enabled: true, last_ok: 0, last_err: String::new() });
            if let Err(e) = store::save_state(&g.st) { g.st.repos.pop(); return Err(format!("Không lưu được danh sách kho: {}", e)); }
        }
        refresh_one(&url)
    });
}

fn refresh_one(url: &str) -> Result<String, String> {
    let parsed = net::fetch_bytes(url, net::MAX_REGISTRY)
        .and_then(|b| String::from_utf8(b).map_err(|_| "Kho không phải văn bản UTF-8".to_string()))
        .and_then(|t| model::parse_registry(&t, url).map(|r| (t, r)));
    let mut g = hub().lock();
    match parsed {
        Ok((t, reg)) => {
            let (n, sk, name) = (reg.entries.len(), reg.skipped, reg.name.clone());
            let _ = store::save_registry(url, &t);
            if let Some(r) = g.st.repos.iter_mut().find(|r| r.url == url) { r.name = name; r.last_ok = now(); r.last_err.clear(); }
            g.regs.insert(url.to_string(), reg);
            g.ver += 1;
            let _ = store::save_state(&g.st);
            Ok(format!("Đã tải kho: {} tiện ích{}", n, if sk > 0 { format!(" ({} mục lỗi bị bỏ qua)", sk) } else { String::new() }))
        }
        Err(e) => {
            if let Some(r) = g.st.repos.iter_mut().find(|r| r.url == url) { r.last_err = e.clone(); }
            let _ = store::save_state(&g.st);
            Err(format!("Không tải được kho: {} (giữ dữ liệu đã lưu lần trước)", e))
        }
    }
}

pub fn refresh_repo(ctx: &egui::Context, url: &str) { let u = url.to_string(); spawn(ctx, format!("repo:{}", url), move || refresh_one(&u)); }

pub fn refresh_all(ctx: &egui::Context) {
    spawn(ctx, "all".to_string(), || {
        let urls: Vec<String> = hub().lock().st.repos.iter().filter(|r| r.enabled).map(|r| r.url.clone()).collect();
        if urls.is_empty() { return Err("Chưa có kho nào đang bật".into()); }
        let (mut ok, mut fail) = (0, 0);
        for u in &urls { if refresh_one(u).is_ok() { ok += 1; } else { fail += 1; } }
        store::clear_icons();
        { let mut g = hub().lock(); g.icons.clear(); }
        let upd = { let g = hub().lock(); g.st.installed.iter().filter(|i| latest(&g.regs, &g.st, i).is_some()).count() };
        let m = format!("Đã làm mới {} kho{}. {}", ok, if fail > 0 { format!(", {} kho lỗi", fail) } else { String::new() }, if upd > 0 { format!("Có {} tiện ích có bản mới.", upd) } else { "Không có bản cập nhật.".to_string() });
        if ok == 0 { Err(m) } else { Ok(m) }
    });
}

pub fn set_repo_enabled(ctx: &egui::Context, url: &str, on: bool) {
    let u = url.to_string();
    spawn(ctx, "cfg".to_string(), move || {
        let mut g = hub().lock();
        let old = match g.st.repos.iter_mut().find(|r| r.url == u) { Some(r) => { let o = r.enabled; r.enabled = on; o } None => return Err("Không thấy kho".into()) };
        if let Err(e) = store::save_state(&g.st) { if let Some(r) = g.st.repos.iter_mut().find(|r| r.url == u) { r.enabled = old; } return Err(e); }
        g.ver += 1;
        Ok(if on { "Đã bật kho".into() } else { "Đã tắt kho (tiện ích đã cài vẫn giữ nguyên)".to_string() })
    });
}

pub fn remove_repo(ctx: &egui::Context, url: &str) {
    let u = url.to_string();
    spawn(ctx, "cfg".to_string(), move || {
        let mut g = hub().lock();
        let p = g.st.repos.iter().position(|r| r.url == u).ok_or_else(|| "Không thấy kho".to_string())?;
        let rec = g.st.repos.remove(p);
        if let Err(e) = store::save_state(&g.st) { g.st.repos.insert(p, rec); return Err(e); }
        g.regs.remove(&u); g.ver += 1;
        store::delete_registry(&u);
        Ok("Đã xóa kho (tiện ích đã cài từ kho này vẫn giữ nguyên)".into())
    });
}

// ---------- Tiện ích ----------
/// Bản mới hơn của một tiện ích đã cài, tìm trong CHÍNH kho đã cài (kho đang bật, có dữ liệu).
pub fn latest<'a>(regs: &'a HashMap<String, Registry>, st: &State, inst: &Installed) -> Option<(String, &'a Entry)> {
    if !st.repos.iter().any(|r| r.url == inst.repo && r.enabled) { return None; }
    let e = regs.get(&inst.repo)?.entries.iter().find(|e| e.id == inst.id)?;
    if ver::newer(&e.version, &inst.version) { Some((inst.repo.clone(), e)) } else { None }
}

/// Lý do không cài được (None = cài được).
pub fn block_reason(e: &Entry) -> Option<String> {
    if e.sha256.is_empty() { return Some("Kho không cung cấp SHA256 hợp lệ nên không cài (để an toàn)".into()); }
    if net::check_url(&e.download_url).is_err() { return Some("Địa chỉ tải không hợp lệ (cần https)".into()); }
    if !e.min_app.is_empty() && ver::newer(&e.min_app, ver::app()) { return Some(format!("Cần JUST.K RS từ bản {} trở lên", e.min_app)); }
    None
}

pub fn install(ctx: &egui::Context, repo: &str, id: &str) {
    let (r, i) = (repo.to_string(), id.to_string());
    spawn(ctx, format!("ext:{}", id), move || do_install(&r, &i));
}

fn do_install(repo: &str, id: &str) -> Result<String, String> {
    let (e, old, was_bad) = {
        let g = hub().lock();
        let e = g.regs.get(repo).and_then(|r| r.entries.iter().find(|x| x.id == id)).cloned().ok_or_else(|| "Tiện ích không còn trong kho (hãy làm mới kho)".to_string())?;
        let old = g.st.installed.iter().find(|i| i.id == id).cloned();
        if let Some(o) = &old { if o.repo != repo { return Err(format!("{} đã được cài từ kho khác; hãy gỡ trước khi cài từ kho này", e.name)); } }
        (e, old, g.bad.contains(id))
    };
    if let Some(m) = block_reason(&e) { return Err(m); }
    if let Some(o) = &old { if o.version == e.version && !was_bad { return Err("Đã cài đúng bản này rồi".into()); } }
    let root = store::root();
    let vseg = store::safe_seg(&e.version);
    let fname = { let last = e.download_url.split('?').next().unwrap_or("").rsplit('/').next().unwrap_or(""); let s = store::safe_seg(last); if last.is_empty() { "package.bin".to_string() } else { s } };
    let tmp = root.join("tmp");
    fs::create_dir_all(&tmp).map_err(|er| format!("Không tạo được thư mục tạm: {}", er))?;
    let part = tmp.join(format!("{}-{}.part", id, vseg));
    let h = hub();
    h.done.store(0, Ordering::Relaxed); h.total.store(e.size, Ordering::Relaxed);
    let (sha, size) = net::download_file(&e.download_url, &part, net::MAX_PACKAGE, &h.done, &h.total)?;
    if sha != e.sha256 { let _ = fs::remove_file(&part); return Err("SHA256 KHÔNG KHỚP: gói bị lỗi hoặc đã bị sửa, đã hủy và không cài".into()); }
    if e.size > 0 && e.size != size { let _ = fs::remove_file(&part); return Err("Dung lượng gói không khớp với kho, đã hủy".into()); }
    let rel = format!("installed/{}/{}/{}", id, vseg, fname);
    let dest = root.join(&rel);
    let dir = dest.parent().map(|p| p.to_path_buf()).ok_or_else(|| "Đường dẫn cài đặt sai".to_string())?;
    fs::create_dir_all(&dir).map_err(|er| { let _ = fs::remove_file(&part); format!("Không tạo được thư mục cài: {}", er) })?;
    if dest.exists() { let _ = fs::remove_file(&dest); }
    fs::rename(&part, &dest).map_err(|er| { let _ = fs::remove_file(&part); format!("Không đặt được gói vào thư mục cài: {}", er) })?;
    let rec = Installed { id: id.to_string(), name: e.name.clone(), version: e.version.clone(), repo: repo.to_string(), file: rel.clone(), sha256: sha, size, at: now(), icon_url: e.icon_url.clone() };
    {
        let mut g = hub().lock();
        let pos = g.st.installed.iter().position(|i| i.id == id);
        match pos { Some(p) => g.st.installed[p] = rec, None => g.st.installed.push(rec) }
        if let Err(er) = store::save_state(&g.st) {
            match (pos, &old) { (Some(p), Some(o)) => g.st.installed[p] = o.clone(), (None, _) => { g.st.installed.pop(); } _ => {} }
            let _ = fs::remove_file(&dest);
            return Err(format!("Không lưu được trạng thái cài đặt, đã hoàn tác: {}", er));
        }
        g.bad.remove(id);
    }
    if let Some(o) = &old { if o.file != rel { if let Some(d) = store::version_dir(o) { let _ = fs::remove_dir_all(d); } } } // dọn bản cũ SAU khi bản mới đã lưu xong
    Ok(format!("Đã {} {} {}", if old.is_some() { "cập nhật" } else { "cài" }, e.name, e.version))
}

pub fn uninstall(ctx: &egui::Context, id: &str) {
    let i = id.to_string();
    spawn(ctx, format!("ext:{}", id), move || {
        let rec = {
            let mut g = hub().lock();
            let p = g.st.installed.iter().position(|x| x.id == i).ok_or_else(|| "Tiện ích chưa được cài".to_string())?;
            let r = g.st.installed.remove(p);
            if let Err(e) = store::save_state(&g.st) { g.st.installed.insert(p, r); return Err(e); }
            g.bad.remove(&i);
            r
        };
        match store::id_dir(&rec.id) {
            Some(d) => match fs::remove_dir_all(&d) { Ok(_) => Ok(format!("Đã gỡ {}", rec.name)), Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(format!("Đã gỡ {}", rec.name)), Err(e) => Ok(format!("Đã gỡ {} khỏi danh sách, nhưng chưa xóa hết file ({})", rec.name, e)) },
            None => Ok(format!("Đã gỡ {} khỏi danh sách", rec.name)),
        }
    });
}

/// Kiểm tra toàn vẹn gói đã cài (băm lại, so SHA256 + dung lượng đã lưu). `only` = một tiện ích, None = tất cả.
pub fn verify(ctx: &egui::Context, only: Option<&str>) {
    let only = only.map(|s| s.to_string());
    spawn(ctx, "verify".to_string(), move || {
        let recs: Vec<Installed> = hub().lock().st.installed.iter().filter(|i| only.as_deref().map_or(true, |o| o == i.id)).cloned().collect();
        if recs.is_empty() { return Err("Chưa có tiện ích nào đã cài để kiểm tra".into()); }
        let (mut ok, mut bad) = (0, 0);
        for r in &recs {
            let good = match store::package_path(r).map(|p| net::hash_file(&p)) { Some(Ok((s, n))) => s == r.sha256 && (r.size == 0 || n == r.size), _ => false };
            let mut g = hub().lock();
            if good { g.bad.remove(&r.id); ok += 1; } else { g.bad.insert(r.id.clone()); bad += 1; }
        }
        let m = format!("Kiểm tra xong: {} gói nguyên vẹn, {} gói hỏng hoặc mất file", ok, bad);
        if bad > 0 { Err(format!("{}. Bấm Cài lại để sửa.", m)) } else { Ok(m) }
    });
}

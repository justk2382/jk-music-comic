//! Thuộc: Cài đặt > Kho tiện ích. Làm: vẽ 3 tab (Tiện ích trong kho, Đã cài, Kho), trang chi tiết, thanh tiến độ; mọi thao tác chỉ gom thành lệnh rồi gửi cho extensions::hub (luồng nền). Không làm: tải mạng, ghi file, cài đặt (extensions/).
//! Danh sách ảo hóa (show_rows), biểu tượng nạp ở nền + texture có trần 200 và được xả khi đóng Cài đặt (QUY_TAC B3).
use crate::core::fold::fold;
use crate::extensions::{hub::{self, Icon, Inner}, model::{Entry, Registry}, store::{Installed, State}, ver};
use crate::ui::common::tooltip::tip;
use egui::{vec2, Align, Color32, Layout, RichText};
use std::{cell::RefCell, collections::{HashMap, HashSet}, sync::Mutex, time::Duration};

const ROW_H: f32 = 50.0;
const LIST_H: f32 = 262.0;
const RED: Color32 = Color32::from_rgb(205, 75, 65);

struct UiS { sub: u8, q: String, url: String, url_err: String, sel_repo: String, sel_id: String, confirm: String, key: (String, u64), repos: Vec<String>, list: Vec<(usize, usize)> }
static UIS: Mutex<UiS> = Mutex::new(UiS { sub: 0, q: String::new(), url: String::new(), url_err: String::new(), sel_repo: String::new(), sel_id: String::new(), confirm: String::new(), key: (String::new(), 0), repos: Vec::new(), list: Vec::new() });
thread_local! { static TEX: RefCell<HashMap<String, egui::TextureHandle>> = RefCell::new(HashMap::new()); }

enum Act { AddRepo(String), RemoveRepo(String), RefreshRepo(String), ToggleRepo(String, bool), RefreshAll, Install(String, String), Uninstall(String), Verify(Option<String>), Icon(String) }

struct V<'a> { regs: &'a HashMap<String, Registry>, icons: &'a mut HashMap<String, Icon>, st: &'a State, bad: &'a HashSet<String>, busy: &'a HashSet<String>, ver: u64 }

/// Gọi khi đóng cửa sổ Cài đặt: xả texture biểu tượng (B3.3) và để biểu tượng nạp lại từ cache đĩa lần sau.
pub fn release() {
    TEX.with(|m| m.borrow_mut().clear());
    hub::hub().lock().icons.retain(|_, v| !matches!(v, Icon::Done));
}

pub fn show(ui: &mut egui::Ui, ctx: &egui::Context) {
    let h = hub::hub();
    h.ensure_loaded(ctx);
    let mut acts: Vec<Act> = Vec::new();
    {
        let mut s = UIS.lock().unwrap_or_else(|e| e.into_inner());
        let mut g = h.lock();
        draw(ui, ctx, &mut s, &mut g, &mut acts);
    }
    for a in acts {
        match a {
            Act::AddRepo(u) => hub::add_repo(ctx, &u), Act::RemoveRepo(u) => hub::remove_repo(ctx, &u), Act::RefreshRepo(u) => hub::refresh_repo(ctx, &u),
            Act::ToggleRepo(u, on) => hub::set_repo_enabled(ctx, &u, on), Act::RefreshAll => hub::refresh_all(ctx),
            Act::Install(r, i) => hub::install(ctx, &r, &i), Act::Uninstall(i) => hub::uninstall(ctx, &i),
            Act::Verify(o) => hub::verify(ctx, o.as_deref()), Act::Icon(u) => h.want_icon(ctx, &u),
        }
    }
}

fn ago(ts: u64) -> String {
    let d = hub::now().saturating_sub(ts);
    if d < 60 { "vừa xong".into() } else if d < 3600 { format!("{} phút trước", d / 60) } else if d < 86400 { format!("{} giờ trước", d / 3600) } else { format!("{} ngày trước", d / 86400) }
}
fn size_txt(b: u64) -> String { if b >= 1 << 20 { format!("{:.1} MB", b as f64 / 1048576.0) } else if b >= 1024 { format!("{:.0} KB", b as f64 / 1024.0) } else { format!("{} B", b) } }

fn draw(ui: &mut egui::Ui, ctx: &egui::Context, s: &mut UiS, g: &mut Inner, acts: &mut Vec<Act>) {
    ui.heading("Kho tiện ích");
    if !g.loaded { ui.label(RichText::new("Đang nạp dữ liệu...").weak()); return; }
    let Inner { st, regs, busy, bad, icons, ver: dver, msg, msg_err, .. } = g;
    let working = busy.iter().any(|k| k == "all" || k == "verify");
    ui.horizontal(|ui| {
        for (i, (n, t)) in [("Tiện ích", "Danh sách tiện ích trong các kho đang bật"), ("Đã cài", "Tiện ích đã cài trên máy, bản mới và tình trạng gói"), ("Kho", "Thêm, bật / tắt, làm mới, xóa địa chỉ kho")].iter().enumerate() {
            if tip(ui.selectable_label(s.sub == i as u8, *n), t).clicked() { s.sub = i as u8; s.sel_id.clear(); s.confirm.clear(); }
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if tip(ui.add_enabled(!working, egui::Button::new("Kiểm tra toàn vẹn")), "Băm lại mọi gói đã cài và so với SHA256 đã lưu để phát hiện gói hỏng / mất").clicked() { acts.push(Act::Verify(None)); }
            if tip(ui.add_enabled(!working, egui::Button::new("Làm mới tất cả")), "Tải lại danh sách của mọi kho đang bật và kiểm tra bản cập nhật").clicked() { acts.push(Act::RefreshAll); }
        });
    });
    if !msg.is_empty() { ui.label(RichText::new(msg.as_str()).size(12.0).color(if *msg_err { RED } else { ui.visuals().weak_text_color() })); }
    if busy.iter().any(|k| k.starts_with("ext:")) {
        let (d, t) = (hub::hub().done.load(std::sync::atomic::Ordering::Relaxed), hub::hub().total.load(std::sync::atomic::Ordering::Relaxed));
        ui.add(egui::ProgressBar::new(if t == 0 { 0.0 } else { (d as f32 / t as f32).min(1.0) }).text(format!("Đang tải gói: {}{}", size_txt(d), if t > 0 { format!(" / {}", size_txt(t)) } else { String::new() })));
    }
    if !busy.is_empty() { ctx.request_repaint_after(Duration::from_millis(300)); }
    ui.separator();
    let mut v = V { regs: &*regs, icons, st: &*st, bad: &*bad, busy: &*busy, ver: *dver };
    if s.sub < 2 && !s.sel_id.is_empty() { detail(ui, ctx, s, &mut v, acts); return; }
    match s.sub { 0 => tab_all(ui, ctx, s, &mut v, acts), 1 => tab_installed(ui, ctx, s, &mut v, acts), _ => tab_repos(ui, s, &v, acts) }
}

// ---------- biểu tượng ----------
fn icon(ui: &mut egui::Ui, ctx: &egui::Context, icons: &mut HashMap<String, Icon>, url: &str, name: &str, sz: f32, acts: &mut Vec<Act>) {
    let (rect, _) = ui.allocate_exact_size(vec2(sz, sz), egui::Sense::hover());
    let mut tid = None;
    if !url.is_empty() {
        if matches!(icons.get(url), Some(Icon::Ready(..))) {
            if let Some(Icon::Ready(w, h, px)) = icons.insert(url.to_string(), Icon::Done) {
                let im = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &px);
                let t = ctx.load_texture("ext_icon", im, egui::TextureOptions::LINEAR);
                TEX.with(|m| {
                    let mut m = m.borrow_mut();
                    if m.len() >= 200 { m.clear(); icons.retain(|_, v| !matches!(v, Icon::Done)); icons.insert(url.to_string(), Icon::Done); } // trần 200 texture
                    m.insert(url.to_string(), t);
                });
            }
        }
        tid = TEX.with(|m| m.borrow().get(url).map(|t| t.id()));
        if tid.is_none() && !icons.contains_key(url) { acts.push(Act::Icon(url.to_string())); }
    }
    match tid {
        Some(t) => { ui.painter().image(t, rect, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE); }
        None => {
            ui.painter().rect_filled(rect, 8.0, ui.visuals().widgets.inactive.bg_fill);
            let ch = name.chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_else(|| "?".into());
            ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, ch, egui::FontId::proportional(sz * 0.5), ui.visuals().text_color());
        }
    }
}

fn find<'a>(regs: &'a HashMap<String, Registry>, repo: &str, id: &str) -> Option<&'a Entry> { regs.get(repo)?.entries.iter().find(|e| e.id == id) }

// ---------- tab Tiện ích ----------
fn rebuild(s: &mut UiS, v: &V) {
    let q = fold(s.q.trim());
    s.repos = v.st.repos.iter().filter(|r| r.enabled && v.regs.contains_key(&r.url)).map(|r| r.url.clone()).collect();
    s.list.clear();
    for (ri, u) in s.repos.iter().enumerate() {
        if let Some(reg) = v.regs.get(u) {
            for (ei, e) in reg.entries.iter().enumerate() {
                if q.is_empty() || fold(&format!("{} {} {} {}", e.name, e.id, e.description, e.tags.join(" "))).contains(&q) { s.list.push((ri, ei)); }
            }
        }
    }
    s.key = (s.q.clone(), v.ver);
}

fn tab_all(ui: &mut egui::Ui, ctx: &egui::Context, s: &mut UiS, v: &mut V, acts: &mut Vec<Act>) {
    ui.horizontal(|ui| {
        ui.label("Tìm");
        tip(ui.add(egui::TextEdit::singleline(&mut s.q).hint_text("Tên, mô tả, nhãn...").desired_width(260.0)), "Tìm tiện ích theo tên, mô tả hoặc nhãn (không cần gõ dấu)");
    });
    if s.key.0 != s.q || s.key.1 != v.ver { rebuild(s, v); }
    if s.list.is_empty() { ui.add_space(6.0); ui.label(RichText::new("Chưa có tiện ích nào. Vào tab Kho để thêm địa chỉ kho, rồi bấm Làm mới.").weak()); return; }
    let (regs, st) = (v.regs, v.st);
    let n = s.list.len();
    egui::ScrollArea::vertical().id_salt("ext_all").auto_shrink([false, false]).max_height(LIST_H).show_rows(ui, ROW_H, n, |ui, range| {
        for i in range {
            let (ri, ei) = s.list[i];
            let repo = s.repos[ri].clone();
            let Some(e) = regs.get(&repo).and_then(|r| r.entries.get(ei)) else { continue };
            let inst = st.installed.iter().find(|x| x.id == e.id);
            ui.horizontal(|ui| {
                icon(ui, ctx, v.icons, &e.icon_url, &e.name, 40.0, acts);
                let w = (ui.available_width() - 150.0).max(80.0);
                ui.vertical(|ui| {
                    ui.set_width(w);
                    ui.horizontal(|ui| { ui.add(egui::Label::new(RichText::new(&e.name).strong()).truncate()); ui.label(RichText::new(format!("v{}", e.version)).size(12.0).weak()); });
                    ui.add(egui::Label::new(RichText::new(&e.description).size(12.0).weak()).truncate());
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if tip(ui.button("Chi tiết"), "Xem thông tin đầy đủ của tiện ích").clicked() { s.sel_repo = repo.clone(); s.sel_id = e.id.clone(); }
                    action_btn(ui, v, e, inst, &repo, acts);
                });
            });
        }
    });
}

/// Nút Cài / Cập nhật / Cài lại / (nhãn Đã cài) cho một tiện ích trong kho.
fn action_btn(ui: &mut egui::Ui, v: &V, e: &Entry, inst: Option<&Installed>, repo: &str, acts: &mut Vec<Act>) {
    let busy = v.busy.contains(&format!("ext:{}", e.id));
    let block = hub::block_reason(e);
    let (label, tipt, go) = match inst {
        None => ("Cài", "Tải gói, kiểm tra SHA256 rồi cài", true),
        Some(i) if v.bad.contains(&i.id) => ("Cài lại", "Gói đã cài bị hỏng hoặc mất: tải lại và kiểm tra SHA256", true),
        Some(i) if ver::newer(&e.version, &i.version) && i.repo == repo => ("Cập nhật", "Tải bản mới, kiểm tra SHA256 rồi thay bản cũ (bản cũ chỉ xóa sau khi bản mới cài xong)", true),
        Some(_) => ("Đã cài", "Đang dùng đúng bản này", false),
    };
    if !go { ui.label(RichText::new(label).weak()); return; }
    let r = ui.add_enabled(!busy && block.is_none(), egui::Button::new(if busy { "Đang xử lý..." } else { label }));
    let t = block.as_deref().unwrap_or(tipt);
    if tip(r, t).clicked() { acts.push(Act::Install(repo.to_string(), e.id.clone())); }
}

// ---------- tab Đã cài ----------
fn tab_installed(ui: &mut egui::Ui, ctx: &egui::Context, s: &mut UiS, v: &mut V, acts: &mut Vec<Act>) {
    let n = v.st.installed.len();
    if n == 0 { ui.label(RichText::new("Chưa cài tiện ích nào.").weak()); return; }
    let (regs, st, bad, busy) = (v.regs, v.st, v.bad, v.busy);
    egui::ScrollArea::vertical().id_salt("ext_inst").auto_shrink([false, false]).max_height(LIST_H).show_rows(ui, ROW_H, n, |ui, range| {
        for i in range {
            let r = &st.installed[i];
            let up = hub::latest(regs, st, r);
            ui.horizontal(|ui| {
                icon(ui, ctx, v.icons, &r.icon_url, &r.name, 40.0, acts);
                let w = (ui.available_width() - 150.0).max(80.0);
                ui.vertical(|ui| {
                    ui.set_width(w);
                    ui.horizontal(|ui| { ui.add(egui::Label::new(RichText::new(&r.name).strong()).truncate()); ui.label(RichText::new(format!("v{}", r.version)).size(12.0).weak()); });
                    if bad.contains(&r.id) { ui.label(RichText::new("Gói hỏng hoặc mất file").size(12.0).color(RED)); }
                    else if let Some((_, e)) = &up { ui.label(RichText::new(format!("Có bản mới v{}", e.version)).size(12.0).strong()); }
                    else { ui.label(RichText::new("Không có bản mới").size(12.0).weak()); }
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if tip(ui.button("Chi tiết"), "Xem thông tin, kiểm tra gói hoặc gỡ cài đặt").clicked() { s.sel_repo = r.repo.clone(); s.sel_id = r.id.clone(); }
                    if let Some((repo, e)) = &up {
                        let b = busy.contains(&format!("ext:{}", r.id));
                        let blk = hub::block_reason(e);
                        if tip(ui.add_enabled(!b && blk.is_none(), egui::Button::new(if b { "Đang xử lý..." } else { "Cập nhật" })), blk.as_deref().unwrap_or("Tải bản mới, kiểm tra SHA256 rồi thay bản cũ")).clicked() { acts.push(Act::Install(repo.clone(), r.id.clone())); }
                    }
                });
            });
        }
    });
}

// ---------- chi tiết ----------
fn kv(ui: &mut egui::Ui, k: &str, val: &str) {
    if val.is_empty() { return; }
    ui.label(RichText::new(k).weak());
    ui.label(val);
    ui.end_row();
}

fn detail(ui: &mut egui::Ui, ctx: &egui::Context, s: &mut UiS, v: &mut V, acts: &mut Vec<Act>) {
    let (repo, id) = (s.sel_repo.clone(), s.sel_id.clone());
    let (regs, st) = (v.regs, v.st);
    let inst = st.installed.iter().find(|x| x.id == id);
    let entry = find(regs, &repo, &id).or_else(|| inst.and_then(|i| find(regs, &i.repo, &id)));
    if entry.is_none() && inst.is_none() { s.sel_id.clear(); return; }
    if tip(ui.button("< Quay lại"), "Về danh sách").clicked() { s.sel_id.clear(); s.confirm.clear(); return; }
    ui.add_space(4.0);
    let name = entry.map(|e| e.name.clone()).or_else(|| inst.map(|i| i.name.clone())).unwrap_or_default();
    let icon_url = entry.map(|e| e.icon_url.clone()).or_else(|| inst.map(|i| i.icon_url.clone())).unwrap_or_default();
    ui.horizontal(|ui| {
        icon(ui, ctx, v.icons, &icon_url, &name, 56.0, acts);
        ui.vertical(|ui| {
            ui.label(RichText::new(&name).size(17.0).strong());
            if let Some(e) = entry { ui.label(RichText::new(format!("Bản trong kho: v{}", e.version)).size(12.0).weak()); }
            if let Some(i) = inst { ui.label(RichText::new(format!("Đang cài: v{}", i.version)).size(12.0).weak()); }
        });
    });
    ui.add_space(4.0);
    if v.bad.contains(&id) { ui.label(RichText::new("Gói đã cài bị hỏng hoặc mất file. Bấm Cài lại để sửa.").color(RED)); }
    ui.horizontal(|ui| {
        if let Some(e) = entry { let rp = if inst.map_or(false, |i| i.repo != repo) { inst.map(|i| i.repo.clone()).unwrap_or(repo.clone()) } else { repo.clone() }; action_btn(ui, v, e, inst, &rp, acts); }
        if inst.is_some() {
            if tip(ui.add_enabled(!v.busy.contains("verify"), egui::Button::new("Kiểm tra gói")), "Băm lại gói đã cài và so với SHA256 đã lưu").clicked() { acts.push(Act::Verify(Some(id.clone()))); }
            if s.confirm == id {
                ui.label("Gỡ tiện ích này?");
                if tip(ui.button("Gỡ"), "Xác nhận gỡ: xóa gói đã cài khỏi máy").clicked() { acts.push(Act::Uninstall(id.clone())); s.confirm.clear(); s.sel_id.clear(); }
                if tip(ui.button("Hủy"), "Không gỡ").clicked() { s.confirm.clear(); }
            } else if tip(ui.add_enabled(!v.busy.contains(&format!("ext:{}", id)), egui::Button::new("Gỡ cài đặt")), "Gỡ tiện ích khỏi máy (cần xác nhận)").clicked() { s.confirm = id.clone(); }
        }
    });
    ui.add_space(6.0);
    egui::ScrollArea::vertical().id_salt("ext_det").auto_shrink([false, false]).max_height(190.0).show(ui, |ui| {
        let rname = st.repos.iter().find(|r| r.url == repo).map(|r| if r.name.is_empty() { r.url.clone() } else { r.name.clone() }).unwrap_or_else(|| repo.clone());
        egui::Grid::new("ext_kv").num_columns(2).spacing([12.0, 4.0]).show(ui, |ui| {
            kv(ui, "Mã", &id);
            if let Some(e) = entry {
                kv(ui, "Tác giả", &e.author); kv(ui, "Loại", &e.category); kv(ui, "Nhãn", &e.tags.join(", ")); kv(ui, "Trang chủ", &e.homepage);
                kv(ui, "Dung lượng", &if e.size > 0 { size_txt(e.size) } else { String::new() }); kv(ui, "Cần app từ", &e.min_app); kv(ui, "Cập nhật kho", &e.updated_at);
                kv(ui, "SHA256", &e.sha256);
            }
            if let Some(i) = inst { kv(ui, "SHA256 đã cài", &i.sha256); kv(ui, "Đã cài", &ago(i.at)); kv(ui, "File", &i.file); }
            kv(ui, "Kho", &rname);
        });
        if let Some(e) = entry {
            ui.add_space(6.0);
            if !e.description.is_empty() { ui.label(&e.description); }
            if !e.details.is_empty() { ui.add_space(4.0); ui.label(RichText::new(&e.details).size(12.5)); }
        }
    });
}

// ---------- tab Kho ----------
fn tab_repos(ui: &mut egui::Ui, s: &mut UiS, v: &V, acts: &mut Vec<Act>) {
    ui.horizontal(|ui| {
        let r = ui.add(egui::TextEdit::singleline(&mut s.url).hint_text("Dán địa chỉ kho (https://...)").desired_width(340.0));
        tip(r, "Địa chỉ của file registry (JSON) do người cung cấp kho đưa. Chỉ nhận https://");
        if tip(ui.button("Thêm kho"), "Thêm kho này vào danh sách và tải dữ liệu ngay").clicked() {
            match crate::extensions::net::check_url(&s.url) {
                Ok(_) => { acts.push(Act::AddRepo(s.url.trim().to_string())); s.url.clear(); s.url_err.clear(); }
                Err(e) => s.url_err = e,
            }
        }
    });
    if !s.url_err.is_empty() { ui.label(RichText::new(&s.url_err).size(12.0).color(RED)); }
    ui.add_space(4.0);
    if v.st.repos.is_empty() { ui.label(RichText::new("Chưa có kho nào. App không kèm sẵn kho; hãy dán địa chỉ kho bạn tin tưởng.").weak()); return; }
    egui::ScrollArea::vertical().id_salt("ext_repos").auto_shrink([false, false]).max_height(LIST_H).show(ui, |ui| {
        for r in &v.st.repos {
            ui.group(|ui| {
                ui.set_width(ui.available_width());
                let title = if r.name.is_empty() { r.url.as_str() } else { r.name.as_str() };
                ui.add(egui::Label::new(RichText::new(title).strong()).truncate());
                ui.add(egui::Label::new(RichText::new(&r.url).size(11.5).weak()).truncate());
                let n = v.regs.get(&r.url).map(|g| g.entries.len());
                if !r.last_err.is_empty() { ui.add(egui::Label::new(RichText::new(format!("Lỗi lần gần nhất: {}", r.last_err)).size(12.0).color(RED)).truncate()); }
                ui.label(RichText::new(match (n, r.last_ok) { (Some(n), t) if t > 0 => format!("{} tiện ích · cập nhật {}", n, ago(t)), (Some(n), _) => format!("{} tiện ích (dữ liệu đã lưu)", n), _ => "Chưa tải dữ liệu".to_string() }).size(12.0).weak());
                let busy = v.busy.contains(&format!("repo:{}", r.url));
                ui.horizontal(|ui| {
                    if tip(ui.add_enabled(!busy, egui::Button::new(if busy { "Đang tải..." } else { "Làm mới" })), "Tải lại danh sách tiện ích của kho này").clicked() { acts.push(Act::RefreshRepo(r.url.clone())); }
                    if tip(ui.button(if r.enabled { "Tắt" } else { "Bật" }), "Tắt kho: ẩn tiện ích của kho khỏi danh sách (tiện ích đã cài vẫn giữ). Bật lại để dùng tiếp").clicked() { acts.push(Act::ToggleRepo(r.url.clone(), !r.enabled)); }
                    if s.confirm == r.url {
                        ui.label("Xóa kho này?");
                        if tip(ui.button("Xóa"), "Xác nhận xóa kho khỏi danh sách (tiện ích đã cài không bị gỡ)").clicked() { acts.push(Act::RemoveRepo(r.url.clone())); s.confirm.clear(); }
                        if tip(ui.button("Hủy"), "Không xóa").clicked() { s.confirm.clear(); }
                    } else if tip(ui.button("Xóa kho"), "Xóa địa chỉ kho khỏi danh sách (cần xác nhận; tiện ích đã cài không bị gỡ)").clicked() { s.confirm = r.url.clone(); }
                });
            });
        }
    });
}

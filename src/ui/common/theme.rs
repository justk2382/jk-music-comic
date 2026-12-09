//! Thuộc: giao diện. Làm: 3 bảng màu (Xám trong mặc định / Tối / Sáng), áp vào egui, màu nền Mica xám trong suốt nhẹ (bg_fill). Không làm: blur thật / Acrylic / backdrop-filter, hiệu ứng; bật Mica của cửa sổ (platform/shell.rs).
use egui::{self, Color32 as C, Stroke};

#[derive(Clone, Copy)]
pub struct Palette { pub bg: C, pub panel: C, pub text: C, pub dim: C, pub accent: C, pub line: C, pub dark: bool, pub mica: C }

pub const THEMES: [(&str, &str); 3] = [("xam_trong", "Xám trong"), ("toi", "Tối"), ("sang", "Sáng")];

pub fn palette(name: &str) -> Palette {
    match name {
        "toi" => Palette { bg: C::from_rgb(24, 25, 28), panel: C::from_rgb(34, 36, 40), text: C::from_rgb(235, 236, 240), dim: C::from_rgb(140, 144, 152), accent: C::from_rgb(235, 236, 240), line: C::from_rgb(60, 63, 70), dark: true, mica: C::from_rgba_unmultiplied(24, 25, 28, 36) },
        "sang" => Palette { bg: C::from_rgb(245, 245, 247), panel: C::WHITE, text: C::from_rgb(28, 29, 33), dim: C::from_rgb(120, 124, 132), accent: C::from_rgb(28, 29, 33), line: C::from_rgb(220, 222, 228), dark: false, mica: C::from_rgba_unmultiplied(245, 245, 247, 36) },
        // Xám trong: số đo từ ảnh app cũ 3.3.12 (nền cửa sổ 212,214,219; khung trang 197,198,204 tối hơn nền; chữ 19,22,29).
        _ => Palette { bg: C::from_rgb(212, 214, 219), panel: C::from_rgb(197, 198, 204), text: C::from_rgb(19, 22, 29), dim: C::from_rgb(85, 94, 111), accent: C::from_rgb(19, 22, 29), line: C::from_rgb(178, 180, 188), dark: false, mica: C::from_rgba_unmultiplied(205, 208, 216, 36) } // mica: app cũ d3.css #win rgba(205,208,216,.66),
    }
}

/// Màu nhấn lấy từ bìa (như app cũ): bìa cam -> nâu đậm (116,46,7). Nền cửa sổ, khung trang, thanh phát GIỮ trung tính; chỉ màu nhấn đổi.
pub fn tinted(p: &Palette, a: C) -> Palette {
    if p.dark { return Palette { accent: a, ..*p }; }
    let un = |x: u8| ((x as f32 - 114.75) / 0.55).clamp(0.0, 255.0) * 0.5; // đảo phép pha trắng của accent_of rồi tối đi một nửa
    Palette { accent: C::from_rgb(un(a.r()) as u8, un(a.g()) as u8, un(a.b()) as u8), ..*p }
}

/// Vệt sáng hình elip tỏa từ `c` (bán kính rx, ry), mờ dần ra ngoài; cắt trong `clip`. Dùng cho pha màu bìa (app cũ: radial-gradient).
fn glow(ui: &egui::Ui, clip: egui::Rect, c: egui::Pos2, rx: f32, ry: f32, col: C) {
    use egui::epaint::{Mesh, Vertex, WHITE_UV};
    let n = 40;
    let mut m = Mesh::default();
    m.vertices.push(Vertex { pos: c, uv: WHITE_UV, color: col });
    for i in 0..n {
        let t = i as f32 / n as f32 * std::f32::consts::TAU;
        m.vertices.push(Vertex { pos: egui::pos2(c.x + rx * t.cos(), c.y + ry * t.sin()), uv: WHITE_UV, color: C::TRANSPARENT });
    }
    for i in 0..n { m.indices.extend_from_slice(&[0, 1 + i as u32, 1 + ((i + 1) % n) as u32]); }
    ui.painter().with_clip_rect(clip).add(egui::Shape::mesh(m));
}

/// Pha màu bìa CHỈ trong khung trang Đang phát (app cũ: 2 vệt tỏa từ góc trên-phải 88%/8% và dưới-trái 6%/100%).
pub fn cover_wash(ui: &egui::Ui, r: egui::Rect, a: C, dark: bool) {
    let k = if dark { 0.16 } else { 0.11 }; // app cũ: pha rất nhẹ (bản 0.0.48 đậm gấp ~3 lần)
    let col = |al: f32| C::from_rgba_unmultiplied(a.r(), a.g(), a.b(), (255.0 * al) as u8);
    let (w, h) = (r.width(), r.height());
    glow(ui, r, egui::pos2(r.left() + 0.88 * w, r.top() + 0.08 * h), 0.9 * w * 0.62, 0.8 * h * 0.62, col(k));
    glow(ui, r, egui::pos2(r.left() + 0.06 * w, r.bottom()), 0.8 * w * 0.64, 0.9 * h * 0.64, col(k * 0.6));
}

static MICA: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// runner.rs đặt true khi cửa sổ đã bật Mica thành công (cửa sổ trong suốt + DWM).
pub fn set_mica(on: bool) { MICA.store(on, std::sync::atomic::Ordering::Relaxed); }
pub fn mica() -> bool { MICA.load(std::sync::atomic::Ordering::Relaxed) }
/// Nền không đặc (Mica): các khung / thanh dùng độ trong suốt khi true.
pub fn glass() -> bool { mica() }
/// Màu nền cửa sổ / thanh tab / thanh phát: Mica thì xám trong suốt nhẹ (thấy mờ hình nền máy), không thì màu đặc của kiểu giao diện. Khung trang / thanh phát dùng `frame_fill`.
static VEIL: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);
static TIMES: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
/// app.rs đặt mỗi khung hình từ cấu hình: độ phủ tối của kính (%) và việc hiện hai số thời gian thanh tua.
pub fn set_veil(pct: u8) { VEIL.store(pct.min(60), std::sync::atomic::Ordering::Relaxed); }
pub fn veil_pct() -> u8 { VEIL.load(std::sync::atomic::Ordering::Relaxed) }
pub fn set_times(on: bool) { TIMES.store(on, std::sync::atomic::Ordering::Relaxed); }
pub fn show_times() -> bool { TIMES.load(std::sync::atomic::Ordering::Relaxed) }
/// Phủ lớp tối rgba(8,10,16, veil) lên màu trong suốt `c` (như app cũ style_glass.css --glass-veil). veil = 0 thì giữ nguyên.
fn with_veil(c: C) -> C {
    let v = veil_pct();
    if v == 0 { return c; }
    let (av, am) = (v as f32 / 100.0, c.a() as f32 / 255.0);
    let ao = av + am * (1.0 - av);
    let mix = |cv: f32, cm: f32| ((cv * av + cm * am * (1.0 - av)) / ao).round().clamp(0.0, 255.0) as u8;
    let un = c.to_srgba_unmultiplied();
    C::from_rgba_unmultiplied(mix(8.0, un[0] as f32), mix(10.0, un[1] as f32), mix(16.0, un[2] as f32), (ao * 255.0).round() as u8)
}
static DENS: [std::sync::atomic::AtomicU8; 3] = [std::sync::atomic::AtomicU8::new(100), std::sync::atomic::AtomicU8::new(100), std::sync::atomic::AtomicU8::new(100)];
/// app.rs đặt mỗi khung hình: độ đậm (%) của thanh tab / khung trang / khung thanh phát.
pub fn set_dens(tab: u8, page: u8, bar: u8) { for (i, v) in [tab, page, bar].into_iter().enumerate() { DENS[i].store(v.min(200), std::sync::atomic::Ordering::Relaxed); } }
/// Hệ số độ đậm (0.0-2.0) của vùng: 0 = thanh tab, 1 = khung trang, 2 = thanh phát.
pub fn dens(zone: usize) -> f32 { DENS[zone].load(std::sync::atomic::Ordering::Relaxed) as f32 / 100.0 }
fn scale_a(c: C, k: f32) -> C { let u = c.to_srgba_unmultiplied(); C::from_rgba_unmultiplied(u[0], u[1], u[2], (u[3] as f32 * k).round().clamp(0.0, 255.0) as u8) }
/// Nền thanh tab: như bg_fill nhưng theo độ đậm riêng.
pub fn tab_fill(p: &Palette) -> C { if glass() { scale_a(bg_fill(p), dens(0)) } else { p.bg } }
pub fn bg_fill(p: &Palette) -> C { if glass() { with_veil(p.mica) } else { p.bg } }

/// Màu khung trang (Mica trong như app cũ d3.css): khung cũng xám trong suốt ~66% (rgba 232,234,238,.6 + lớp phủ rgba 60,64,78,.16 = rgba 190,193,199,.66), thấy mờ hình nền máy. Không Mica thì màu đặc.
pub fn frame_fill(p: &Palette) -> C {
    if !glass() { return p.panel; }
    scale_a(with_veil(if !p.dark && p.panel == C::from_rgb(197, 198, 204) { C::from_rgba_unmultiplied(190, 193, 199, 56) } else { C::from_rgba_unmultiplied(p.panel.r(), p.panel.g(), p.panel.b(), 56) }), dens(1))
}

pub fn apply(ctx: &egui::Context, p: &Palette) {
    let mut v = if p.dark { egui::Visuals::dark() } else { egui::Visuals::light() };
    v.panel_fill = bg_fill(p);
    v.window_fill = p.panel;
    v.override_text_color = Some(p.text);
    v.window_stroke = Stroke::new(1.0_f32, p.line);
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.line);
    ctx.set_visuals(v);
}

/// Font đậm / bán đậm (egui không tự làm đậm): dùng `bold(size)` / `semi(size)`.
static FS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(100);
/// Cỡ chữ vùng (%): app.rs đặt trước khi vẽ Thanh phát / trang Đang phát, rồi trả về 100.
pub fn set_fs(pct: u16) { FS.store(pct.clamp(50, 200) as u32, std::sync::atomic::Ordering::Relaxed); ZW.store(PW.load(std::sync::atomic::Ordering::Relaxed), std::sync::atomic::Ordering::Relaxed); }
/// Độ đậm chữ (QUY_TAC B10): 0 = giữ như code, 1 = Thường, 2 = Đậm, 3 = Mỏng. PW = của cả trang; ZW = đang áp dụng (khu có đặt riêng thì ghi đè trang).
static PW: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);
static ZW: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);
/// Độ đậm lưu ở phần tử [1] của mã khu (f.fs*) trong bố cục.
pub fn weight_of(d: Option<&[f32; 3]>) -> u8 { d.map_or(0, |v| v[1].round().clamp(0.0, 3.0) as u8) }
/// Đặt cỡ chữ + độ đậm cả trang (app.rs gọi trước khi vẽ trang; trả về `set_page(100, 0)` sau khi vẽ).
pub fn set_page(pct: u16, w: u8) { PW.store(w, std::sync::atomic::Ordering::Relaxed); set_fs(pct); }
/// Đặt cỡ chữ khu = cỡ gốc `base` nhân (100 + chênh)% (chênh lấy từ cfg.now_ui.layout, mã f.fs*).
pub fn set_zone(base: u16, d: Option<&[f32; 3]>) { set_fs(((base as f32) * (100.0 + d.map_or(0.0, |v| v[0])) / 100.0).clamp(50.0, 200.0) as u16); let w = weight_of(d); if w != 0 { ZW.store(w, std::sync::atomic::Ordering::Relaxed); } }
pub fn fs_get() -> u16 { FS.load(std::sync::atomic::Ordering::Relaxed) as u16 }
pub fn fz(size: f32) -> f32 { size * FS.load(std::sync::atomic::Ordering::Relaxed) as f32 / 100.0 }
fn zw() -> u8 { ZW.load(std::sync::atomic::Ordering::Relaxed) }
pub fn plain(size: f32) -> egui::FontId { match zw() { 2 => bold(size), 3 => egui::FontId::new(fz(size), egui::FontFamily::Name("light".into())), _ => egui::FontId::proportional(fz(size)) } }
pub fn bold(size: f32) -> egui::FontId { match zw() { 1 => egui::FontId::proportional(fz(size)), 3 => egui::FontId::new(fz(size), egui::FontFamily::Name("light".into())), _ => egui::FontId::new(fz(size), egui::FontFamily::Name("bold".into())) } }
pub fn semi(size: f32) -> egui::FontId { match zw() { 1 => egui::FontId::proportional(fz(size)), 2 => egui::FontId::new(fz(size), egui::FontFamily::Name("bold".into())), 3 => egui::FontId::new(fz(size), egui::FontFamily::Name("light".into())), _ => egui::FontId::new(fz(size), egui::FontFamily::Name("semi".into())) } }

/// Nạp Segoe UI của Windows (nếu có) để chắc đủ dấu tiếng Việt; thêm bản đậm / bán đậm. Không có thì dùng font mặc định (luôn khai báo đủ họ font để không lỗi).
pub fn load_fonts(ctx: &egui::Context) {
    let mut f = egui::FontDefinitions::default();
    // Android (A2): font hệ thống có đủ dấu tiếng Việt (Roboto / Noto), nạp TRƯỚC khi dựng họ đậm / bán đậm.
    #[cfg(target_os = "android")]
    for (k, list) in [("and_lat", &["Roboto-Regular.ttf", "NotoSans-Regular.ttf", "DroidSans.ttf"][..]), ("and_sym", &["NotoSansSymbols-Regular-Subsetted.ttf"][..])] {
        if let Some(b) = list.iter().find_map(|n| std::fs::read(format!("/system/fonts/{n}")).ok()) {
            f.font_data.insert(k.into(), std::sync::Arc::new(egui::FontData::from_owned(b)));
            let v = f.families.entry(egui::FontFamily::Proportional).or_default();
            if k == "and_lat" { v.insert(0, k.into()); } else { v.push(k.into()); }
        }
    }
    let base = f.families.get(&egui::FontFamily::Proportional).cloned().unwrap_or_default();
    let reg = |f: &mut egui::FontDefinitions, key: &str, file: &str, fam: Option<egui::FontFamily>| -> bool {
        match std::fs::read(format!(r"C:\Windows\Fonts\{}", file)) {
            Ok(bytes) => {
                f.font_data.insert(key.into(), std::sync::Arc::new(egui::FontData::from_owned(bytes)));
                if let Some(fam) = fam { let mut v = vec![key.to_string()]; v.extend(f.families.get(&egui::FontFamily::Proportional).cloned().unwrap_or_default()); f.families.insert(fam, v); }
                true
            }
            Err(_) => false,
        }
    };
    if reg(&mut f, "segoe", "segoeui.ttf", None) { f.families.entry(egui::FontFamily::Proportional).or_default().insert(0, "segoe".into()); }
    // Chữ Hàn / Nhật / Hoa: nạp font hệ thống làm dự phòng (thiếu thì hiện ô vuông). Nạp TRƯỚC khi dựng họ đậm / bán đậm để chúng cũng có dự phòng.
    for (k, file) in [("cjk_kr", "malgun.ttf"), ("cjk_jp", "YuGothR.ttc"), ("cjk_cn", "msyh.ttc"), ("cjk_sym", "seguisym.ttf"), ("sym_his", "seguihis.ttf"), ("sym_mdl", "segmdl2.ttf"), ("ind_nir", "Nirmala.ttc"), ("afr_ebr", "ebrima.ttf")] {
        if reg(&mut f, k, file, None) { f.families.entry(egui::FontFamily::Proportional).or_default().push(k.into()); }
    }
    let b = reg(&mut f, "segoe_b", "segoeuib.ttf", Some(egui::FontFamily::Name("bold".into())));
    let sb = reg(&mut f, "segoe_sb", "seguisb.ttf", Some(egui::FontFamily::Name("semi".into())));
    let lt = reg(&mut f, "segoe_l", "segoeuil.ttf", Some(egui::FontFamily::Name("light".into())));
    if !lt { f.families.insert(egui::FontFamily::Name("light".into()), base.clone()); } // Mỏng: Segoe UI Light (không có thì dùng font thường)
    if !b { f.families.insert(egui::FontFamily::Name("bold".into()), base.clone()); }
    if !sb { let fb = f.families.get(&egui::FontFamily::Name("bold".into())).cloned().unwrap_or(base); f.families.insert(egui::FontFamily::Name("semi".into()), fb); }
    // Hàn đậm: lời Karaoke / tên bài in đậm cần Malgun Gothic Bold (không có thì giữ font thường)
    if reg(&mut f, "cjk_kr_b", "malgunbd.ttf", None) {
        for nm in ["bold", "semi"] { if let Some(v) = f.families.get_mut(&egui::FontFamily::Name(nm.into())) { v.insert(1.min(v.len()), "cjk_kr_b".into()); } }
    }
    ctx.set_fonts(f);
}

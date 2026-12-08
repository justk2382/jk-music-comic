//! Thuộc: thanh tab > nút nguồn truyện. Làm: nạp MỘT lần ảnh logo thật của 2 website (Góc Truyện Tranh, HentaiVN; nhúng sẵn trong exe, đã thu nhỏ cao 56 px) thành texture. Không làm: vẽ nút / đổi nguồn (tabbar.rs), gọi mạng.
use egui::{ColorImage, Context, Id, TextureHandle, TextureOptions};

const GOC: &[u8] = include_bytes!("logos/goc.png");
const HVN: &[u8] = include_bytes!("logos/hvn.png");

/// Texture logo (goc = Góc Truyện Tranh). Giải mã lần đầu rồi giữ trong bộ nhớ egui (~30 KB), không giải mã lại.
pub fn get(ctx: &Context, goc: bool) -> Option<TextureHandle> {
    let id = Id::new(("src_logo", goc));
    if let Some(t) = ctx.data(|d| d.get_temp::<TextureHandle>(id)) { return Some(t); }
    let img = image::load_from_memory(if goc { GOC } else { HVN }).ok()?.to_rgba8();
    let (w, h) = (img.width() as usize, img.height() as usize);
    let ci = ColorImage::from_rgba_unmultiplied([w, h], img.as_raw());
    let t = ctx.load_texture(if goc { "logo_goc" } else { "logo_hvn" }, ci, TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, t.clone()));
    Some(t)
}

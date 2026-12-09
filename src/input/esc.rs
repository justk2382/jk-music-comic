//! Thuộc: phím Esc. Làm: nhớ thứ tự các bảng đang mở; Esc chỉ đóng bảng mở SAU CÙNG (mở trước đóng sau). Không làm: đóng bảng (mỗi bảng tự đóng khi `hit` trả true).
use egui::{Context, Id, Key};

/// Các bảng / lớp phủ có tham gia thứ tự Esc.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Ov { Settings, Audio, Quick, CSearch, Menu, Artist, Detail, Reader, Edit, Bulk, Cover, Lyric }

/// Danh sách bảng đang mở theo thứ tự mở (cuối = mở sau cùng).
#[derive(Default)]
pub struct Stack { v: Vec<Ov> }

impl Stack {
    /// Gọi MỘT lần đầu mỗi khung hình với trạng thái mở / đóng hiện tại của từng bảng.
    pub fn sync(&mut self, ctx: &Context, open: &[(Ov, bool)]) {
        for &(o, on) in open {
            if on { if !self.v.contains(&o) { self.v.push(o); } } else { self.v.retain(|x| *x != o); }
        }
        let top = self.v.last().copied();
        ctx.data_mut(|d| d.insert_temp(Id::new("esc_top"), top));
    }
}

/// True khi vừa bấm Esc VÀ `o` là bảng mở sau cùng: bảng đó tự đóng mình.
pub fn hit(ctx: &Context, o: Ov) -> bool {
    ctx.input(|i| i.key_pressed(Key::Escape) || i.key_pressed(super::keymap::BACK_KEY)) && ctx.data(|d| d.get_temp::<Option<Ov>>(Id::new("esc_top"))).flatten() == Some(o)
}

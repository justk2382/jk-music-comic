//! Thuộc: cử chỉ (Android). Làm: danh sách đã cuộn tới đầu, đè giữ ngón tay đứng yên 1,5 giây = làm mới (như F5); vẽ thanh tiến độ mảnh ở mép trên. Không làm: làm mới (trang tự gọi khi `tick` trả true), tắt trên PC.
use egui::{pos2, Color32, Context, Id, LayerId, Order, Pos2, Rect, Stroke};
use std::sync::Mutex;
use std::time::{Duration, Instant};

const HOLD_MS: u64 = 1500; // đè giữ bao lâu thì làm mới

struct Hold { t0: Option<Instant>, anchor: Option<Pos2>, fired: bool }
static HOLD: Mutex<Hold> = Mutex::new(Hold { t0: None, anchor: None, fired: false });

/// Gọi mỗi khung hình ngay sau khi vẽ danh sách. `at_top`: danh sách đang ở đầu; `area`: vùng danh sách. True đúng MỘT lần khi đủ 1,5 giây.
pub fn tick(ctx: &Context, at_top: bool, area: Rect) -> bool {
    if !cfg!(target_os = "android") { return false; }
    let mut h = HOLD.lock().unwrap_or_else(|e| e.into_inner());
    let (down, pos) = ctx.input(|i| (i.pointer.primary_down(), i.pointer.interact_pos()));
    if !down { h.t0 = None; h.anchor = None; h.fired = false; return false; }
    if h.fired { return false; }
    if h.t0.is_none() { // v1.1.12: bắt đầu đếm khi vừa chạm ở đầu danh sách; sau đó tay trượt đi đâu cũng KHÔNG reset, chỉ nhấc tay mới hủy
        match pos { Some(p) if at_top && area.contains(p) => { h.t0 = Some(Instant::now()); h.anchor = Some(p); } _ => return false }
    }
    let el = h.t0.map_or(0, |t| t.elapsed().as_millis() as u64);
    if el >= HOLD_MS { h.t0 = None; h.anchor = None; h.fired = true; return true; }
    let f = el as f32 / HOLD_MS as f32;
    if f > 0.1 { ctx.layer_painter(LayerId::new(Order::Foreground, Id::new("pull_hold"))).line_segment([area.left_top(), pos2(area.left() + area.width() * f, area.top())], Stroke::new(3.0, Color32::from_rgb(120, 160, 255))); }
    ctx.request_repaint_after(Duration::from_millis(60));
    false
}

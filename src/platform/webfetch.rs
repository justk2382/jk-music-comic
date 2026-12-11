//! Thuộc: nền tảng (dùng cho COMIC). Làm: cầu nối trình duyệt nhúng WebView2 (thư viện wry) MỞ KHI CẦN: khi lấy dữ liệu website bị chặn (403 / hết hạn) thì mở một khung ẩn, vào trang website (tự qua Cloudflare, tự nhớ đăng nhập trong thư mục .WebView2 cạnh file exe), chạy fetch() trong trang và trả kết quả; rảnh ~30 giây thì ĐÓNG HẲN (RAM / CPU về như cũ). Không làm: vẽ lưới / bìa (ui/comic), phân tích dữ liệu (comic/api.rs).
//! Dựng lại ý tưởng của app cũ (modules/comic/host_fetch.py, JS_RUN: lấy mã JWT từ localStorage / cookie rồi fetch trong trang). Thư viện wry (MIT/Apache-2.0), chỉ Windows. v0.5.16: THỬ NGHIỆM, người dùng đồng ý "không được thì xóa".
use std::sync::{mpsc, Arc, OnceLock};

static WAKE: OnceLock<Arc<dyn Fn() + Send + Sync>> = OnceLock::new();

/// Khung chạy đăng ký cách đánh thức luồng giao diện (gửi UserEvent::Web).
pub fn set_wake(f: Arc<dyn Fn() + Send + Sync>) { let _ = WAKE.set(f); }
fn wake() { if let Some(f) = WAKE.get() { f(); } }

/// Gọi từ luồng nền: lấy nội dung `host + path` bằng fetch() trong trang website. Chặn tối đa ~40 giây.
pub fn fetch(host: &str, path: &str) -> Result<String, String> {
    imp::run(host, path, None)
}

/// v0.6.20: POST dạng form (application/x-www-form-urlencoded) trong trang website (đã đăng nhập sẵn trong khung nhúng).
pub fn post(host: &str, path: &str, body: &str) -> Result<String, String> {
    imp::run(host, path, Some(body.to_string()))
}

/// v0.7.1: đọc các khóa localStorage (cách nhau bằng dấu phẩy) của trang website đã đăng nhập trong khung nhúng (app cũ host_fetch.py `storage`). Trả JSON {khóa: chuỗi}. Chỉ đọc.
pub fn storage(host: &str, keys: &str) -> Result<String, String> {
    imp::run(host, &format!("__ls__:{keys}"), None)
}

/// v0.6.20: HIỆN khung website để người dùng đăng nhập (như app cũ: đăng nhập một lần trong khung nhúng, hồ sơ nhớ lại). Chặn tối đa ~40 giây (gọi từ luồng nền).
pub fn login(host: &str) -> Result<(), String> {
    imp::run(host, "__login__", None).map(|_| ())
}

/// Gọi từ luồng giao diện khi nhận UserEvent::Web: xử lý yêu cầu đang chờ, tạo / đóng khung ẩn.
pub fn pump(win: &winit::window::Window) { imp::pump(win); }

/// v0.8.6: true = giữ khung ẩn lâu hơn khi rảnh (dùng khi website chặn ứng dụng nên mọi yêu cầu phải qua khung nhúng).
pub fn keep_alive(on: bool) { imp::keep_alive(on); }

/// Đóng (ẩn) khung website đang hiện.
pub fn hide() { imp::hide(); }
/// Khung website đang hiện (chỉ gọi từ luồng giao diện).
pub fn shown() -> bool { imp::shown() }
/// v1.2.20: số lần khung website đã đóng (trang COMIC thấy số đổi thì xóa dòng lỗi cũ và tải lại).
pub fn closed_gen() -> u64 { imp::closed_gen() }

#[allow(dead_code)]
type Reply = mpsc::Sender<Result<String, String>>;

#[cfg(windows)]
mod imp {
    use super::{wake, Reply};
    use std::{cell::RefCell, collections::HashMap, sync::{atomic::{AtomicBool, AtomicU64, Ordering}, mpsc, Mutex}, time::{Duration, Instant}};
    use winit::window::Window;

    static IDLE_S: AtomicU64 = AtomicU64::new(8); // v0.8.6: 8 giây; khi website chặn ứng dụng (phải đi qua khung nhúng) thì giữ khung ẩn 180 giây để mở truyện không phải chờ khởi động lại ~10 giây mỗi lần
    fn idle() -> Duration { Duration::from_secs(IDLE_S.load(Ordering::Relaxed)) }
    pub fn keep_alive(on: bool) { IDLE_S.store(if on { 180 } else { 8 }, Ordering::Relaxed); } // v0.5.19: 30 -> 8 (khung nhúng tốn CPU khi mở; hồ sơ đã nhớ đăng nhập nên mở lại nhanh)
    struct Job { id: u64, host: String, path: String, body: Option<String> }
    struct Web { wv: wry::WebView, host: String, last: Instant, shown: bool }

    static GEN: AtomicU64 = AtomicU64::new(0);
    static LOGIN: AtomicBool = AtomicBool::new(false); // v1.2.20: khung đang hiện để ĐĂNG NHẬP (không tự đóng)
    pub fn closed_gen() -> u64 { GEN.load(Ordering::Relaxed) }
    // v1.2.20: trang vừa tải xong mà không còn là trang xác minh Cloudflare thì báo 299 => tự đóng khung
    const CHK: &str = "(function(){var t=(document.title||'').toLowerCase();if(t.indexOf('just a moment')<0&&t.indexOf('attention required')<0&&t.indexOf('moment')<0&&!document.querySelector('#challenge-form,#cf-challenge-running,iframe[src*=challenges]'))window.ipc.postMessage('0|299|ok');})()";
    static NEXT: AtomicU64 = AtomicU64::new(1);
    static READY: AtomicBool = AtomicBool::new(false);
    static TIMER: AtomicBool = AtomicBool::new(false);
    static READY_AT: Mutex<Option<Instant>> = Mutex::new(None); // v0.7.18: lúc trang nhúng tải xong (đọc localStorage phải chờ trang tự đồng bộ lịch sử đọc từ tài khoản)
    static LSW: AtomicBool = AtomicBool::new(false);
    const LS_WAIT: Duration = Duration::from_secs(4);
    static WIN_W: AtomicU64 = AtomicU64::new(1000);
    static WIN_H: AtomicU64 = AtomicU64::new(700);
    static JOBS: Mutex<Vec<Job>> = Mutex::new(Vec::new());
    static PEND: Mutex<Option<HashMap<u64, Reply>>> = Mutex::new(None);
    thread_local! { static WV: RefCell<(Option<Web>, Vec<Job>)> = RefCell::new((None, Vec::new())); }

    fn pend<R>(f: impl FnOnce(&mut HashMap<u64, Reply>) -> R) -> R {
        let mut g = PEND.lock().unwrap_or_else(|e| e.into_inner());
        f(g.get_or_insert_with(HashMap::new))
    }

    pub fn run(host: &str, path: &str, body: Option<String>) -> Result<String, String> {
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let (tx, rx) = mpsc::channel();
        pend(|m| { m.insert(id, tx); });
        JOBS.lock().unwrap_or_else(|e| e.into_inner()).push(Job { id, host: host.to_string(), path: path.to_string(), body });
        wake();
        let r = rx.recv_timeout(Duration::from_secs(40)).unwrap_or_else(|_| Err("trình duyệt nhúng không phản hồi".to_string()));
        pend(|m| { m.remove(&id); });
        r
    }

    fn answer(id: u64, r: Result<String, String>) { if let Some(tx) = pend(|m| m.get(&id).cloned()) { let _ = tx.send(r); } }

    const JS: &str = "(function(id,u,m,b){var h={'X-Requested-With':'XMLHttpRequest','Accept':'application/json, text/plain, */*'},t='',A='',R=/eyJ[\\w-]+\\.[\\w-]+\\.[\\w-]*/,i,v,c=document.cookie.split(';');try{A=(localStorage.getItem('Authorization')||'').replace(/^[\"']+|[\"']+$/g,'');v=A.match(R);if(v)t=/^Bearer /i.test(A)?A:'Bearer '+v[0];for(i=0;i<localStorage.length&&!t;i++){v=(localStorage.getItem(localStorage.key(i))||'').match(R);if(v)t='Bearer '+v[0];}for(i=0;i<c.length&&!t;i++){try{v=decodeURIComponent(c[i]).match(R);if(v)t='Bearer '+v[0];}catch(e){}}if(t)h['Authorization']=t;}catch(e){}if(m==='POST')h['Content-Type']='application/x-www-form-urlencoded; charset=UTF-8';fetch(u,{credentials:'include',method:m,headers:h,body:b||undefined}).then(function(r){return r.text().then(function(d){window.ipc.postMessage(id+'|'+r.status+'|'+d);});}).catch(function(e){window.ipc.postMessage(id+'|0|'+String(e)+' @'+location.href+' | '+document.title);});})(__ID__,__URL__,__METHOD__,__BODY__)";

    const LS: &str = "(function(id,k){var o={},i;for(i=0;i<k.length;i++){try{o[k[i]]=localStorage.getItem(k[i])||'';}catch(e){o[k[i]]='';}}window.ipc.postMessage(id+'|200|'+JSON.stringify(o));})(__ID__,__KEYS__)";

    fn create(win: &Window, host: &str) -> Result<Web, String> {
        READY.store(false, Ordering::Relaxed);
        let wv = wry::WebViewBuilder::new()
            .with_url(format!("{host}/"))
            .with_visible(false)
            .with_focused(false) // không giành bàn phím của cửa sổ app (nếu không phím 1-6, ô tìm kiếm bị kẹt)
            .with_bounds(wry::Rect { position: wry::dpi::LogicalPosition::new(0.0f64, 0.0f64).into(), size: wry::dpi::LogicalSize::new(900.0f64, 700.0f64).into() })
            .with_ipc_handler(|req: wry::http::Request<String>| {
                let mut p = req.body().splitn(3, '|');
                let (Some(id), Some(st), Some(body)) = (p.next(), p.next(), p.next()) else { return };
                let (Ok(id), Ok(st)) = (id.parse::<u64>(), st.parse::<u16>()) else { return };
                if (200..300).contains(&st) { set_shown(false); answer(id, Ok(body.to_string())); return; }
                if st == 0 || st == 403 { set_shown(true); } // bị chặn / không tải được: hiện khung để người dùng xem và bấm xác minh (Cloudflare)
                answer(id, Err(format!("mã {st}: {}. Khung website đã hiện lên: bấm ô xác minh (nếu có) rồi bấm thanh lỗi để thử lại (cần xác minh)", why(body))));
            })
            .with_on_page_load_handler(|ev, _url| { if matches!(ev, wry::PageLoadEvent::Finished) { *READY_AT.lock().unwrap_or_else(|e| e.into_inner()) = Some(Instant::now()); READY.store(true, Ordering::Relaxed); if !LOGIN.load(Ordering::Relaxed) { WV.with(|c| { if let Ok(c) = c.try_borrow() { if let Some(w) = c.0.as_ref() { if w.shown { let _ = w.wv.evaluate_script(CHK); } } } }); } wake(); } })
            .build_as_child(win)
            .map_err(|e| format!("không mở được trình duyệt nhúng: {e}"))?;
        Ok(Web { wv, host: host.to_string(), last: Instant::now(), shown: false })
    }

    /// Lý do ngắn: tiêu đề trang (<title>) hoặc đầu nội dung.
    fn why(body: &str) -> String {
        let t = body.find("<title>").and_then(|i| body[i + 7..].find("</title>").map(|j| body[i + 7..i + 7 + j].trim().to_string()));
        t.unwrap_or_else(|| body.chars().take(120).collect::<String>().replace('\n', " "))
    }

    /// Hiện / ẩn khung trình duyệt nhúng (chạy trên luồng giao diện).
    fn apply(w: &mut Web, on: bool) {
        if w.shown == on { return; }
        w.shown = on;
        let (ww, hh) = (WIN_W.load(Ordering::Relaxed) as f64, WIN_H.load(Ordering::Relaxed) as f64);
        let (bw, bh) = ((ww - 160.0).clamp(400.0, 1100.0), (hh - 200.0).clamp(300.0, 700.0));
        if on { let _ = w.wv.set_bounds(wry::Rect { position: wry::dpi::LogicalPosition::new(80.0f64, 90.0f64).into(), size: wry::dpi::LogicalSize::new(bw, bh).into() }); }
        let _ = w.wv.set_visible(on);
        if !on { let _ = w.wv.focus_parent(); LOGIN.store(false, Ordering::Relaxed); GEN.fetch_add(1, Ordering::Relaxed); wake(); } // v1.2.20: đóng ở mọi trang, báo trang COMIC tải lại // ẩn khung: trả bàn phím về cửa sổ app
    }

    fn set_shown(on: bool) {
        WV.with(|c| {
            let Ok(mut c) = c.try_borrow_mut() else { return };
            let Some(w) = c.0.as_mut() else { return };
            apply(w, on);
        });
    }

    pub fn hide() { set_shown(false); }
    pub fn shown() -> bool { WV.with(|c| c.try_borrow().map_or(false, |c| c.0.as_ref().map_or(false, |w| w.shown))) }

    fn jstr(s: &str) -> String { format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\"")) }

    pub fn pump(win: &Window) {
        { let sz = win.inner_size().to_logical::<f64>(win.scale_factor()); WIN_W.store(sz.width as u64, Ordering::Relaxed); WIN_H.store(sz.height as u64, Ordering::Relaxed); }
        let fresh: Vec<Job> = std::mem::take(&mut *JOBS.lock().unwrap_or_else(|e| e.into_inner()));
        WV.with(|c| {
            let mut c = c.borrow_mut();
            let (web, wait) = &mut *c;
            wait.extend(fresh);
            wait.retain(|j| pend(|m| m.contains_key(&j.id))); // bỏ yêu cầu đã hết hạn chờ
            if wait.is_empty() {
                if web.as_ref().map_or(false, |w| !w.shown && w.last.elapsed() >= idle()) { if let Some(w) = web.as_ref() { let _ = w.wv.focus_parent(); } *web = None; READY.store(false, Ordering::Relaxed); } // rảnh: đóng hẳn khung ẩn
                return;
            }
            if web.as_ref().map_or(false, |w| !w.shown && w.host != wait[0].host) { if let Some(w) = web.as_ref() { let _ = w.wv.focus_parent(); } *web = None; READY.store(false, Ordering::Relaxed); } // v0.8.8: đổi nguồn (Góc Truyện <-> HentaiVnx) thì mở lại khung đúng website, tránh gọi nhầm tên miền cũ (lỗi 404)
            if web.is_none() {
                match create(win, &wait[0].host) {
                    Ok(w) => *web = Some(w),
                    Err(e) => { for j in wait.drain(..) { answer(j.id, Err(e.clone())); } return; }
                }
            }
            let Some(w) = web.as_mut() else { return };
            w.last = Instant::now();
            let (lg, rest): (Vec<Job>, Vec<Job>) = std::mem::take(wait).into_iter().partition(|j| j.path == "__login__"); // v0.6.20: yêu cầu hiện khung để đăng nhập (không cần chờ trang tải xong)
            *wait = rest;
            for j in lg { LOGIN.store(true, Ordering::Relaxed); apply(w, true); answer(j.id, Ok(String::new())); }
            if wait.is_empty() { return; }
            if !w.shown { let _ = w.wv.focus_parent(); } // khung ẩn không được giữ bàn phím
            if !READY.load(Ordering::Relaxed) { return; }
            let (go, rest): (Vec<Job>, Vec<Job>) = std::mem::take(wait).into_iter().partition(|_| true);
            *wait = rest;
            for j in go {
                if j.path.starts_with("__ls__:") { // v0.7.18: chờ ~4 giây sau khi trang tải xong để website kịp nạp lịch sử đọc của tài khoản vào localStorage
                    let el = READY_AT.lock().unwrap_or_else(|e| e.into_inner()).map_or(LS_WAIT, |t| t.elapsed());
                    if el < LS_WAIT {
                        wait.push(j);
                        if !LSW.swap(true, Ordering::Relaxed) { let d = LS_WAIT - el + Duration::from_millis(100); std::thread::spawn(move || { std::thread::sleep(d); LSW.store(false, Ordering::Relaxed); wake(); }); }
                        continue;
                    }
                }
                if let Some(ks) = j.path.strip_prefix("__ls__:") { // v0.7.1: đọc localStorage (chỉ đọc)
                    let arr = ks.split(',').map(jstr).collect::<Vec<_>>().join(",");
                    let js = LS.replace("__ID__", &j.id.to_string()).replace("__KEYS__", &format!("[{arr}]"));
                    if let Err(e) = w.wv.evaluate_script(&js) { answer(j.id, Err(format!("lỗi chạy trong trang: {e}"))); }
                    continue;
                }
                let js = JS.replace("__ID__", &j.id.to_string()).replace("__URL__", &jstr(&j.path)).replace("__METHOD__", &jstr(if j.body.is_some() { "POST" } else { "GET" })).replace("__BODY__", &j.body.as_deref().map_or("null".to_string(), jstr)); // đường dẫn tương đối: luôn cùng nguồn với trang đang mở
                if let Err(e) = w.wv.evaluate_script(&js) { answer(j.id, Err(format!("lỗi chạy trong trang: {e}"))); }
            }
        });
        if !TIMER.swap(true, Ordering::Relaxed) { // hẹn một lần để kiểm tra đóng khung khi rảnh
            std::thread::spawn(|| { std::thread::sleep(idle() + Duration::from_secs(2)); TIMER.store(false, Ordering::Relaxed); wake(); });
        }
    }
}

#[cfg(not(windows))]
mod imp {
    pub fn run(h: &str, p: &str, b: Option<String>) -> Result<String, String> { crate::platform::proxy::run(h, p, b) } // v0.8.55: không có WebView2 => đi qua Worker (platform/proxy.rs)
    pub fn keep_alive(_on: bool) {}
    pub fn pump(_w: &winit::window::Window) {}
    pub fn hide() {}
    pub fn shown() -> bool { false }
    pub fn closed_gen() -> u64 { 0 }
}

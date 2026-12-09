// Thuộc: build Android. Làm: nối thư viện C++ (libc++) tĩnh vào libjustk_rs.so vì oboe (âm thanh) viết bằng C++; thiếu thì app tắt ngay lúc mở (lỗi `__cxa_pure_virtual`). Không làm: gì cho bản PC.
fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").map_or(false, |o| o == "android") {
        println!("cargo:rustc-link-lib=c++_static");
        println!("cargo:rustc-link-lib=c++abi");
    }
    println!("cargo:rerun-if-changed=build.rs");
}

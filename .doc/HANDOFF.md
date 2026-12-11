# HANDOFF - JUST.K RS (ghi đè cuối mỗi lượt)
## 1. Phiên bản
- v1.3.12 (lượt 285): bộ máy Kho tiện ích độc lập (src/extensions/ + Cài đặt > TIỆN ÍCH > Kho tiện ích). Chỉ nền tảng, chưa có tiện ích cụ thể, chưa chạy mã tiện ích.
## 2. Việc còn lại
1. Chờ người dùng build và thử với một kho thật (tự dán địa chỉ). 2. Giai đoạn sau: giải nén + nạp gói theo loại tiện ích (chưa yêu cầu). 3. ReplayGain R128; AAudio Exclusive (cũ).
## 3. Lỗi / nghi vấn
- CHƯA biên dịch v1.3.12 (người dùng yêu cầu gửi update trước): nếu build lỗi, sửa trong src/extensions/ hoặc ui/settings/ext_view.rs.
- Đồng bộ Hi-Res sang điện thoại (v1.3.11): Chưa xác minh.
## 4. Quyết định gần đây
- QUY_TAC B48: không hardcode kho / tiện ích, không tự thêm tiện ích cụ thể; SHA256 bắt buộc; chỉ https; sha2 0.10 CẦN NGƯỜI DÙNG DUYỆT.
- Không làm tiện ích tải nhạc từ dịch vụ trả phí (đã từ chối trước đó). Tài liệu Mornye chỉ để tham khảo, không chép mã.
## 5. Kiểm thử
- v1.3.12 chưa biên dịch; v1.3.11 cargo check Linux đạt.
## 6. Người dùng cần làm
- update.py, build.bat, báo lỗi; duyệt thư viện sha2; thử Cài đặt > Kho tiện ích > Kho > dán địa chỉ kho.
## 7. Đọc tiếp
- QUY_TAC (B6, B48); src/extensions/model.rs (định dạng kho).

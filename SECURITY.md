# Chính Sách Bảo Mật (Security Policy)

## Cam Kết Kiến Trúc An Toàn v2.0

**Vietnamese for Window** xử lý sự kiện bàn phím ở mức hệ điều hành để tạo dấu Tiếng Việt, do đó tính minh bạch và an toàn bảo mật được đặt ở mức ưu tiên cao nhất:

1. **100% Offline & Zero Telemetry:** Phần mềm không chứa bất kỳ mã kết nối mạng nào (`WinHTTP`, `WinInet`, `Winsock`, HTTP client đều hoàn toàn không tồn tại trong mã nguồn).
2. **Zero External Crate Dependencies:** Dự án không kéo bất kỳ gói phụ thuộc bên thứ ba nào từ mạng trong quá trình biên dịch, loại bỏ hoàn toàn nguy cơ tấn công chuỗi cung ứng (supply-chain attacks).
3. **Không Lưu Nhật Ký Phím (Zero Keylogging):**
   - Bộ đệm âm tiết chỉ giữ tối đa các ký tự của từ đang gõ trong RAM để tính toán dấu thanh và lập tức ghi đè bằng byte `0` (`zero-wipe`) ngay khi kết thúc từ, chuyển cửa sổ hoặc thoát ứng dụng.
   - Module thống kê hiệu suất (`src/engine/stats.rs`) chỉ đếm các con số thống kê (WPM trong 60 giây gần nhất, số từ Việt/Anh) và tuyệt đối không lưu bất kỳ nội dung văn bản hay ký tự nào.
4. **Lịch Sử Clipboard RAM-Only & Chống Lưu Mật Khẩu:**
   - Danh sách 20 mục sao chép gần nhất cho hộp công cụ Spotlight chỉ tồn tại trong RAM của phiên làm việc và được ghi đè bằng byte `0` ngay khi đóng phần mềm.
   - Hệ thống lắng nghe Clipboard kiểm tra đầy đủ các cờ loại trừ chuẩn Windows (`ExcludeClipboardContentFromMonitorProcessing`, `CanIncludeInClipboardHistory`, `Clipboard Viewer Ignore`) để bỏ qua hoàn toàn dữ liệu nhạy cảm từ các trình quản lý mật khẩu (Bitwarden, 1Password, KeePass...).
5. **An Toàn Auto Clicker:** Module Auto Clicker thuần Rust được tắt mặc định, chỉ chạy khi người dùng chủ động kích hoạt, khóa ngưỡng tối thiểu `>= 10 ms`, gắn chữ ký `VFW_AUTOCLICK_MAGIC` để hook chuột bỏ qua và luôn có phím dừng khẩn cấp `Shift + Esc`.
6. **Không Dùng Packer / Obfuscator & Quyền Tối Thiểu (`asInvoker`):** Tệp thực thi phát hành là mã máy Rust biên dịch tĩnh nguyên bản, không dùng UPX và chạy ở quyền người dùng chuẩn (`asInvoker`).

## Phiên Bản Được Hỗ Trợ

| Phiên bản | Trạng thái hỗ trợ bảo mật |
| :--- | :--- |
| `2.0.x` | Đang được hỗ trợ tích cực |
| `1.0.x` | Nên nâng cấp lên `2.0.x` |

## Báo Cáo Lỗ Hổng Bảo Mật

Nếu bạn phát hiện bất kỳ vấn đề bảo mật nào trong dự án:
- Vui lòng mở báo cáo bảo mật riêng tư qua tính năng **Report a vulnerability (GitHub Security Advisories)** tại kho lưu trữ: https://github.com/namt72424-rgb/vietnamese-for-window/security/advisories
- Không công khai mã khai thác (exploit) trước khi bản vá chính thức được phát hành.
- Mọi báo cáo hợp lệ sẽ được xác nhận và xử lý nhanh nhất có thể.

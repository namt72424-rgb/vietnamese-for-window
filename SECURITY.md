# Chính Sách Bảo Mật (Security Policy)

## Cam Kết Kiến Trúc An Toàn v2.0

**Vietnamese for Window** xử lý sự kiện bàn phím ở mức hệ điều hành để tạo dấu Tiếng Việt, do đó tính minh bạch và an toàn bảo mật được đặt ở mức ưu tiên cao nhất:

1. **100% Offline & Zero Telemetry:** Phần mềm không chứa bất kỳ mã kết nối mạng nào (`ws2_32.dll`, `WinHTTP`, `WinInet`, `Winsock`, HTTP client đều hoàn toàn không tồn tại trong bảng Import/IAT của mã nguồn).
2. **Zero External Crate Dependencies:** Dự án không kéo bất kỳ gói phụ thuộc bên thứ ba nào từ mạng trong quá trình biên dịch, loại bỏ hoàn toàn nguy cơ tấn công chuỗi cung ứng (supply-chain attacks).
3. **Không Lưu Nhật Ký Phím & Xóa Sạch RAM Khả Biến (Volatile Zero-Wipe):**
   - Bộ đệm âm tiết và bộ đệm tạm giữ tối đa các ký tự của từ đang gõ trong RAM để tính toán dấu thanh và lập tức ghi đè bằng `core::ptr::write_volatile` kèm `compiler_fence(Ordering::SeqCst)` (`src/engine/secure_mem.rs`) ngay khi kết thúc từ, chuyển cửa sổ hoặc thoát ứng dụng — đảm bảo trình biên dịch không tối ưu bỏ qua bước xóa bộ nhớ.
   - Tài nguyên hệ điều hành và GDI (`HANDLE`, `HDC`, `HGDIOBJ`, `HHOOK`, `HWINEVENTHOOK`, khóa Clipboard) được bọc bởi RAII Guards (`src/platform/raii.rs`) chống rò rỉ tài nguyên.
   - Module thống kê hiệu suất (`src/engine/stats.rs`) chỉ đếm các con số thống kê (WPM trong 60 giây gần nhất, số từ Việt/Anh) và tuyệt đối không lưu bất kỳ nội dung văn bản hay ký tự nào.
4. **Lịch Sử Clipboard RAM-Only & Chống Lưu Mật Khẩu:**
   - Danh sách 20 mục sao chép gần nhất cho hộp công cụ Spotlight chỉ tồn tại trong RAM của phiên làm việc và được xóa đè volatile (`secure_zero_string`) ngay khi đóng phần mềm.
   - Hệ thống lắng nghe Clipboard kiểm tra đầy đủ các cờ loại trừ chuẩn Windows (`ExcludeClipboardContentFromMonitorProcessing`, `CanIncludeInClipboardHistory`, `Clipboard Viewer Ignore`) để bỏ qua hoàn toàn dữ liệu nhạy cảm từ các trình quản lý mật khẩu (Bitwarden, 1Password, KeePass...).
5. **Kiến Trúc Thân Thiện Anti-Cheat & Cô Lập Auto Clicker Tại Thời Điểm Biên Dịch:**
   - **Bản phát hành mặc định (`default = []`):** Không biên dịch module Auto Clicker (`auto_clicker.rs`), không chứa API tổng hợp chuột (`INPUT_MOUSE`, `SetCursorPos`) và không cài đặt Global Mouse Hook (`WH_MOUSE_LL`, được thay thế hoàn toàn bằng `SetWinEventHook` chuẩn trợ năng của Windows).
   - **Tạm gỡ Hook động khi chơi Game:** Khi game fullscreen hoặc tiến trình bảo vệ (`game_exclusions`) ở tiền cảnh, phần mềm chủ động gọi `UnhookWindowsHookEx` gỡ hoàn toàn `WH_KEYBOARD_LL` và chỉ cài đặt lại khi quay về ứng dụng desktop bình thường.
   - **Bản tùy chọn `--features auto-clicker`:** Tắt mặc định, chỉ chạy khi người dùng chủ động kích hoạt, khóa ngưỡng tối thiểu `>= 10 ms`, gắn chữ ký `VFW_AUTOCLICK_MAGIC` để hook bỏ qua và luôn có phím dừng khẩn cấp `Shift + Esc`.
6. **Không Dùng Packer / Obfuscator & Quyền Tối Thiểu (`asInvoker`):** Tệp thực thi phát hành là mã máy Rust biên dịch tĩnh nguyên bản (`+crt-static`), không dùng UPX hay mã hóa chuỗi, không gọi API chèn tiến trình (`VirtualAllocEx`, `WriteProcessMemory`, `CreateRemoteThread`), và chạy ở quyền người dùng chuẩn (`asInvoker`, `uiAccess="false"`).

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
### 2. `SECURITY.md` (Cập nhật cơ chế `write_volatile`, RAII và cô lập Auto Clicker)

```markdown
# Chính Sách Bảo Mật (Security Policy)

## Cam Kết Kiến Trúc An Toàn v2.0

**Vietnamese for Window** xử lý sự kiện bàn phím ở mức hệ điều hành để tạo dấu Tiếng Việt, do đó tính minh bạch và an toàn bảo mật được đặt ở mức ưu tiên cao nhất:

1. **100% Offline & Zero Telemetry:** Phần mềm không chứa bất kỳ mã kết nối mạng nào (`WinHTTP`, `WinInet`, `Winsock`, HTTP client đều hoàn toàn không tồn tại trong mã nguồn).
2. **Zero External Crate Dependencies:** Dự án không kéo bất kỳ gói phụ thuộc bên thứ ba nào từ mạng trong quá trình biên dịch, loại bỏ hoàn toàn nguy cơ tấn công chuỗi cung ứng (supply-chain attacks).
3. **Không Lưu Nhật Ký Phím & Xóa Sạch RAM Chống Tối Ưu Hóa (`write_volatile`):**
   - Bộ đệm âm tiết chỉ giữ tối đa các ký tự của từ đang gõ trong RAM để tính toán dấu thanh và lập tức ghi đè bằng `core::ptr::write_volatile` kèm `compiler_fence(Ordering::SeqCst)` (`src/engine/secure_mem.rs`) ngay khi kết thúc từ, chuyển cửa sổ hoặc thoát ứng dụng để trình biên dịch không thể lược bỏ thao tác xóa bộ nhớ.
   - Module thống kê hiệu suất (`src/engine/stats.rs`) chỉ đếm các con số thống kê (WPM trong 60 giây gần nhất, số từ Việt/Anh) và tuyệt đối không lưu bất kỳ nội dung văn bản hay ký tự nào.
4. **Lịch Sử Clipboard RAM-Only & Chống Lưu Mật Khẩu:**
   - Danh sách 20 mục sao chép gần nhất cho hộp công cụ Spotlight chỉ tồn tại trong RAM của phiên làm việc và được ghi đè bằng `write_volatile` ngay khi đóng phần mềm.
   - Hệ thống lắng nghe Clipboard kiểm tra đầy đủ các cờ loại trừ chuẩn Windows (`ExcludeClipboardContentFromMonitorProcessing`, `CanIncludeInClipboardHistory`, `Clipboard Viewer Ignore`) để bỏ qua hoàn toàn dữ liệu nhạy cảm từ các trình quản lý mật khẩu (Bitwarden, 1Password, KeePass...).
5. **Cô Lập Auto Clicker & Thân Thiện Anti-Cheat:**
   - Module Auto Clicker được tách sau cờ biên dịch tùy chọn `--features auto-clicker` (tắt hoàn toàn trong bản phát hành mặc định, không có mã `INPUT_MOUSE` hay `WH_MOUSE_LL`). Khi biên dịch kèm tính năng này, module vẫn khóa ngưỡng tối thiểu `>= 10 ms`, gắn chữ ký `VFW_AUTOCLICK_MAGIC` và hỗ trợ phím dừng khẩn cấp `Shift + Esc`.
   - Khi người dùng vào Game có Anti-Cheat hoặc ứng dụng toàn màn hình, bộ gõ tự động tạm gỡ `WH_KEYBOARD_LL` và chỉ cài lại khi quay về desktop.
6. **Không Dùng Packer / Obfuscator & Quyền Tối Thiểu (`asInvoker`):** Tệp thực thi phát hành là mã máy Rust biên dịch tĩnh nguyên bản, quản lý tài nguyên Win32/GDI bằng các lớp RAII (`src/platform/raii.rs`), không dùng UPX và chạy ở quyền người dùng chuẩn (`asInvoker`).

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
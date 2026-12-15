# Vietnamese for Window v2.0 — Flagship Edition

**Vietnamese for Window** (`vietnamese-for-window`) là bộ gõ Tiếng Việt, bộ trợ năng nhập liệu 1 chạm và tiện ích tăng năng suất toàn diện cho mọi phiên bản Windows (**Windows 7 / 8 / 10 / 11 — x64 & x86**), viết **100% bằng Rust thuần + Native Win32 API**, không phụ thuộc bất kỳ runtime hay thư viện ngoài nào.

*English summary below — **Vietnamese for Window v2.0** is a pure-Rust, zero-dependency native Win32 Vietnamese IME, accessibility suite, and productivity toolkit compatible with Windows 7 / 8 / 10 / 11 (x64 & x86).*

- **Phiên bản / Version:** `2.0.0`
- **Tác giả / Publisher:** `namt72424-rgb`
- **Kho mã nguồn / Repository:** https://github.com/namt72424-rgb/vietnamese-for-window
- **Giấy phép / License:** MIT License — Copyright (c) 2026 namt72424-rgb
- **Tệp thực thi chính / Main Binary:** `VietnameseForWindow.exe`

---

## Bảng So Sánh Tính Năng v1.0 vs v2.0 (Feature Comparison)

| Nhóm tính năng / Category | v1.0 | v2.0 Flagship Edition |
| :--- | :--- | :--- |
| **Lõi bộ gõ / Core IME** | Telex, VNI, VIQR + 4 bảng mã (`Unicode`, `Tổ hợp`, `VNI Win`, `TCVN3`) | Giữ nguyên độ chính xác + thêm tiền tố gõ tắt ký hiệu (`//date`, `//now`, ...) |
| **Chỉ báo V/E cạnh con trỏ** | Chưa có | **Mới:** Viên thuốc `V`/`E` trong suốt xuyên chuột cạnh con trỏ (`caret_indicator.rs`) |
| **Cứu chữ gõ nhầm (Retro-Fix)** | Chưa có | **Mới:** `Ctrl+Shift+R` cứu chữ quên bật Việt, `Ctrl+Shift+K` sửa lỗi CapsLock, giữ nguyên Clipboard gốc |
| **Gõ tắt động (Dynamic Macros)** | Tĩnh (chỉ chữ thường/HOA) | **Mới:** Hỗ trợ `{date}`, `{iso_date}`, `{time}`, `{datetime}`, `{weekday_vn}` qua Win32 `GetLocalTime` |
| **Hộp công cụ Spotlight** | Chưa có | **Mới:** `Ctrl+Alt+Space` mở Lịch sử Clipboard RAM-Only (chống lưu mật khẩu) & Kho Ký tự Đặc biệt |
| **Chế độ Game / Fullscreen** | Chưa có | **Mới:** Tự phát hiện Game/Trình chiếu toàn màn hình, ẩn overlay và tạm chuyển `[E]` |
| **Tự phục hồi Hook (Watchdog)** | Hook cơ bản | **Mới:** Tự tái cài đặt `WH_KEYBOARD_LL` / `WH_MOUSE_LL` sau Sleep/Hibernate/Unlock |
| **Tối ưu Phần cứng & Auto Clicker** | Chưa có | **Mới:** Quét GPU/RAM/Hz tự chọn `HighQuality / Balanced / UltraLight` + Auto Clicker thuần Rust (tắt mặc định) |
| **Thống kê, Gõ thử & Sao lưu** | Cấu hình `.ini` | **Mới:** Bộ đếm WPM Offline (không lưu phím), Ô Gõ Thử Trực Tiếp, Xuất/Nhập `.json` |

---

## Bảng Phím Tắt Đầy Đủ (Complete Shortcuts Reference)

| Tổ hợp phím / Hotkey | Chức năng (Tiếng Việt) | Function (English) |
| :--- | :--- | :--- |
| `Ctrl + Shift` hoặc `Alt + Z` | Chuyển nhanh Tiếng Việt (`V`) / Tiếng Anh (`E`) | Toggle Vietnamese (`V`) / English (`E`) |
| `Ctrl + Shift + R` | Cứu đoạn chữ bôi đen gõ nhầm khi quên bật Việt | Retro-fix selected ASCII text into Vietnamese |
| `Ctrl + Shift + K` | Sửa lỗi bật nhầm CapsLock (`xIN CHÀO` → `Xin chào`) | Fix inverted CapsLock on selected text |
| `Ctrl + Alt + Space` | Mở / Ẩn Hộp công cụ nhanh Spotlight | Open / Hide Spotlight Quick Palette |
| `Ctrl + Shift + F5` | Mở Bảng điều khiển chính | Open Main Control Dashboard |
| `Ctrl + Shift + F6` | Chuyển mã nhanh văn bản trong Clipboard | Convert Clipboard text encoding |
| `Ctrl + Shift + F7` | Mở / Ẩn Bàn phím ảo Tiếng Việt 1 chạm | Toggle One-Touch Vietnamese OSK |
| `F6` (tùy chọn `F6–F10`) | Bật / Tắt Auto Clicker (khi đã bật trong tab Auto Clicker) | Toggle Auto Clicker (disabled by default) |
| `Shift + Esc` | Dừng khẩn cấp Auto Clicker ngay lập tức | Emergency stop Auto Clicker immediately |

---

## Cam Kết Minh Bạch & Bảo Mật (Security & Privacy Architecture)

1. **100% Offline & Zero External Crates:** Không chứa mã kết nối mạng (`WinHTTP`, `WinInet`, `Winsock` hoàn toàn không có). Không phụ thuộc crate ngoài (`0` external crates), loại bỏ hoàn toàn rủi ro chuỗi cung ứng.
2. **Lịch sử Clipboard RAM-Only & Chống Lưu Mật Khẩu:**
   - Hộp công cụ Spotlight chỉ giữ tối đa **20 mục văn bản gần nhất trong RAM** và ghi đè byte `0` (`zero-wipe`) khi thoát hoặc khi bấm *Xóa sạch RAM*. Tuyệt đối không ghi xuống ổ cứng.
   - Tự động kiểm tra định dạng loại trừ chuẩn Windows (`ExcludeClipboardContentFromMonitorProcessing`, `CanIncludeInClipboardHistory`, `Clipboard Viewer Ignore`) để **không bao giờ lưu mật khẩu** sao chép từ Bitwarden, 1Password, KeePass hay các trình quản lý mật khẩu.
3. **Thống kê WPM Chỉ Đếm Số — Không Ghi Phím (Zero Keylogging):** `TypingStats` chỉ lưu bộ đếm số từ theo cửa sổ trượt 60 giây trong RAM; không lưu bất kỳ ký tự nào người dùng đã gõ. Bộ đệm âm tiết được xóa sạch bằng byte `0` ngay khi kết thúc từ.
4. **Auto Clicker Tắt Mặc Định & An Toàn:** Mặc định phím tắt Auto Clicker ở trạng thái **TẮT**; ngưỡng chu kỳ tối thiểu bị khóa an toàn `>= 10 ms`; gắn chữ ký `dwExtraInfo` riêng để hook chuột bỏ qua hoàn toàn chống giật; luôn hỗ trợ dừng khẩn cấp `Shift + Esc`.
5. **Tương Thích Ngược Windows 7 / 8 / 10 / 11:** Liên kết tĩnh hoàn toàn (`+crt-static`). Mọi API của Windows 8/10/11 (`DXGI`, `DwmSetWindowAttribute`, `SetProcessDpiAwarenessContext`, `SHQueryUserNotificationState`, `AddClipboardFormatListener`, `WTSRegisterSessionNotification`) được tải động an toàn qua `LoadLibraryW` + `GetProcAddress` kèm fallback cho Windows 7.

---

## Kiến Trúc Dự Án (Project Structure)

```text
vietnamese-for-window/
├── .cargo/config.toml
├── .github/workflows/
│   ├── ci.yml
│   └── release.yml
├── installer/
│   └── vietnamese-for-window.iss
├── src/
│   ├── lib.rs
│   ├── main.rs
│   ├── config.rs
│   ├── engine/
│   │   ├── mod.rs
│   │   ├── syllable.rs
│   │   ├── rules.rs
│   │   ├── telex.rs
│   │   ├── vni.rs
│   │   ├── viqr.rs
│   │   ├── english.rs
│   │   ├── macro_expand.rs
│   │   ├── retro_fix.rs
│   │   ├── converter.rs
│   │   └── stats.rs
│   ├── platform/
│   │   ├── mod.rs
│   │   ├── compat.rs
│   │   ├── hardware.rs
│   │   ├── fullscreen.rs
│   │   ├── auto_clicker.rs
│   │   ├── hook.rs
│   │   ├── sender.rs
│   │   ├── app_detect.rs
│   │   ├── voice.rs
│   │   ├── clipboard.rs
│   │   └── autostart.rs
│   └── ui/
│       ├── mod.rs
│       ├── theme.rs
│       ├── tray.rs
│       ├── floating_bar.rs
│       ├── caret_indicator.rs
│       ├── palette.rs
│       ├── main_window.rs
│       ├── osk.rs
│       ├── accent_popup.rs
│       └── cheat_sheet.rs
├── tests/
│   └── comprehensive_tests.rs
├── build.rs
├── Cargo.toml
├── LICENSE
├── README.md
├── SECURITY.md
└── CONTRIBUTING.md
```

---

## Hướng Dẫn Biên Dịch & Đóng Gói (Build From Source)

```powershell
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release --target x86_64-pc-windows-msvc
cargo build --release --target i686-pc-windows-msvc
```

### Chế độ Portable (Portable Mode)
Đặt `VietnameseForWindow.exe` (hoặc `VietnameseForWindow-Portable-x64.exe`) kèm tệp rỗng `portable.flag` (hoặc `config.ini`) trong cùng thư mục để lưu cấu hình cục bộ mà không chạm tới thư mục hệ thống.

---

## Bản Quyền (License)

Phát hành theo giấy phép **MIT License** — Copyright (c) 2026 `namt72424-rgb`. Xem chi tiết tại [LICENSE](LICENSE)

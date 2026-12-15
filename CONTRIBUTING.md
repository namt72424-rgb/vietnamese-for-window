# Hướng Dẫn Đóng Góp (Contributing Guide)

Cảm ơn bạn đã quan tâm đóng góp cho **Vietnamese for Window**! Để giữ mã nguồn tinh gọn, siêu nhanh và dễ kiểm chứng bảo mật, vui lòng tuân thủ các nguyên tắc kỹ thuật dưới đây.

## Nguyên Tắc Cốt Lõi

1. **100% Pure Rust & Native Win32 API:**
   - Không thêm các framework giao diện nặng hoặc crate phụ thuộc ngoài không cần thiết.
   - Tầng `src/engine/` phải giữ độc lập hoàn toàn với hệ điều hành để chạy kiểm thử đơn vị siêu nhanh trên mọi môi trường.
2. **Tương Thích Ngược Windows 7 / 8 / 10 / 11:**
   - Mọi hàm Win32 chỉ xuất hiện từ Windows 8.1/10/11 trở lên bắt buộc phải tải động trong `src/platform/compat.rs` qua `LoadLibraryW` + `GetProcAddress` và có nhánh dự phòng an toàn.
3. **Quy Tắc Mã Nguồn Sạch Tuyệt Đối (Zero-Comment Policy):**
   - Toàn bộ mã nguồn công khai (`.rs`, `.toml`, `.yml`, `.iss`, `.gitignore`) **không sử dụng bất kỳ dòng ghi chú (comments) nào**.
   - Mã nguồn phải tự giải nghĩa rõ ràng thông qua tên kiểu dữ liệu, tên hàm và cấu trúc module mạch lạc theo chuẩn Rust idiomatic.
   - Chỉ giữ lại cú pháp bắt buộc của ngôn ngữ: thuộc tính Rust (`#[...]`, `#![...]`), chuỗi URL (`"https://..."`), chỉ thị tiền xử lý Inno Setup (`#define`, `#if`, `#ifndef`, `#endif`) và tiêu đề Markdown (`#`) trong các tệp `.md`.

## Quy Trình Kiểm Tra Trước Khi Gửi Pull Request

Chạy đầy đủ các bước sau và đảm bảo tất cả đều đạt `0` lỗi, `0` cảnh báo:

```powershell
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
```

## Bản Quyền Đóng Góp

Mọi đóng góp gửi vào dự án đều đồng ý phân phối dưới cùng giấy phép **MIT License** của dự án.

# Biên dịch SmoothPet V5.3.1 trên Windows x64

Thư mục gốc gồm hai workspace Rust, mã nguồn công cụ C# và tài liệu tiếng Việt. Dùng README.md để chạy ứng dụng và TODO.md để xem tình trạng kiểm thử. Giữ nguyên các giấy phép của hai dự án. UPSTREAM.md và UPSTREAM.txt là tài liệu từ dự án gốc.

## Biên dịch

1. Cài Rust stable x64 với Cargo và công cụ liên kết. Có thể dùng Visual Studio C++ Build Tools kèm Windows SDK với MSVC hoặc MinGW-w64 x64 có gcc và windres trong PATH với GNU. Công cụ C# dùng trình biên dịch .NET Framework 4.x 64-bit có sẵn trên nhiều máy Windows 10/11. Cần thư viện .NET Framework 4.5 trở lên. Giữ nguyên hai tệp Cargo.lock. Lần đầu Cargo cần kết nối để lấy các thư viện còn thiếu.
2. Từ thư mục này chạy .\Build-V5.3.3.cmd trong PowerShell. File .exe cùng các tài liệu và giấy phép được chép vào dist. Nếu dùng MinGW có chèn manifest mặc định, kiểm tra tài nguyên manifest khi thay đổi bộ công cụ. Smooth đã khai báo manifest riêng. Máy build dùng Rust 1.101.0 x86_64-pc-windows-gnu và MinGW-w64. Biến môi trường cấu hình release được đặt trong script.
3. Thoát bản cũ rồi chạy .\dist\smooth.exe --try để kiểm tra ở chế độ song song với thanh Windows. Thoát bằng .\dist\smooth.exe --quit. Kiểm tra tên phiên bản qua .\dist\smooth.exe --version và .\dist\PetCursor.exe --smooth-info.

## Kiểm thử

- Trong smooth chạy cargo test --workspace --release --locked --no-fail-fast
- Trong cat-cursor-main chạy cargo test --workspace --release --locked --features eco --no-fail-fast
- Các bài thử cần desktop được đánh dấu ignored. Đóng bản đang chạy, đặt SMOOTH_HOME thành đường dẫn tuyệt đối tới một thư mục thử nghiệm trống và SMOOTH_TEST thành 1 trong phiên PowerShell riêng. Đặt PetCursor.exe mới cạnh file test smooth-<hash>.exe mà Cargo báo ở dòng Running unittests src/main.rs của smooth-shell. Chạy file test với --ignored --exact TÊN --nocapture, mỗi lần một tên trong danh sách dưới.
  - app::panel_pixels chạy cửa sổ thử trên desktop Windows với các điểm màu tạm ở tâm trang. Không che cửa sổ thử. Bài này đo vị trí nội dung sau khi chuyển trang và kiểm tra thao tác chuột, phím, bảng nổi, Settings và chế độ giảm chuyển động.
  - app::interaction_smoke kiểm tra thay đổi nhanh kích thước đảo Pet, chuyển ứng dụng, thu nhỏ, mở lại, phím đang ghép và xác nhận của bộ gõ.
  - activity::discover_companions đọc các biểu tượng mà Windows có trên máy thử, không gửi nhấp chuột.
  - cursor::managed_windows_smoke mở hai phiên lần lượt và đổi thú trong mỗi phiên.
  - zones::layout_smoke sắp xếp, lưu và khôi phục hai cửa sổ thử tạm.
  - cadence::bench_pet đo nhịp vẽ ngoài màn hình. Kết quả không đo số khung hình do DWM trình chiếu.
- Dựng giao diện mẫu bằng .\dist\smooth.exe --render hub-alerts alerts.png vi hoặc thay hub-alerts bằng hub-today, hub-tools, hub-live, quick, wifi, weather, prism, prism-idle, party, settings-pet, settings-cursor, settings-general, settings-bar, settings-apps. Bỏ vi để dựng tiếng Anh.

## Tổ chức mã

- smooth/crates/shell/src có app.rs điều phối, acts.rs và input.rs nhận thao tác, local.rs dịch nhãn mới, cadence.rs đặt lịch vẽ, activity.rs nhận biết tác vụ và ứng dụng ở khay, zones.rs sắp xếp cửa sổ, cursor.rs điều phối tiến trình PetCursor.
- views/settings.rs, views/hub.rs, views/bar.rs và pet.rs vẽ giao diện tương ứng. overlay.rs và surface.rs quản lý các lớp trên màn hình. smooth/crates/core/src/config.rs lưu cấu hình.
- cat-cursor-main/crates/cat-app/src/platform/win_mac.rs quản lý vòng lặp. Các lớp nhân vật, chuyển động tương tác và chỗ nghỉ nằm trong win_mac/layered.rs, win_mac/visits.rs và win_mac/nest.rs.
- Xem PETCURSOR-BRIDGE.md để thử hợp đồng trao đổi dữ liệu giữa hai dự án.

## Đo ngoài màn hình

Trong PowerShell tại thư mục gốc sau khi biên dịch, chạy lần lượt với Python 3 trên Windows x64.

    python -X utf8 checks/probe53.py dist
    python -X utf8 checks/room53.py dist
    python -X utf8 checks/toys53.py dist

Các bài thử dùng --smooth-bench để mô phỏng con trỏ và đặt cửa sổ lớp ngoài màn hình. Kiểm tra kích thước phòng giả định màn hình chính đủ lớn để không bị thu nhỏ tự động. Tạo ảnh phòng bằng cargo run --manifest-path cat-cursor-main/Cargo.toml --release --locked -p cat-render --example habitats trong thư mục dành riêng cho ảnh. Ví dụ này tạo ba ảnh PNG trong thư mục hiện tại.

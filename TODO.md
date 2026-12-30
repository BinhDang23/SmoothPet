# V5.3.3

Đã kiểm tra bản release V5.3.3 bằng trình vẽ của ứng dụng ở cả giao diện sáng và tối cho bốn kiểu hạn mức, cùng ba mức pin 12%, 43% và 100%. Đã giải nén thử và kiểm tra phiên bản smooth.exe. Hai file PetCursor khớp từng byte với gói V5.3.2.

Bộ test smooth-shell có 130 bài đạt, 6 bài bỏ qua và 1 bài báo lỗi. Khi mở rộng cụm trạng thái trong bố cục thử ở chiều rộng 1920, Pill dịch 9 đơn vị giao diện. Cũng tái hiện được trên mã nguồn V5.3.2 đầu vào. Còn cần xác nhận thao tác mute với thiết bị âm thanh thật.

- [x] Tách nút mute khỏi vùng kéo và giữ nút mixer.
- [x] Hiển thị số bên trong pin và đổi màu theo dung lượng.
- [x] Thêm bốn kiểu AI limits vào Settings, lưu lựa chọn và hỗ trợ nhiều tài khoản.
- [ ] Đối chiếu mute với loa và tai nghe thật, kiểm tra chuyển màu pin khi rút sạc.
- [ ] So sánh thời điểm đặt lại với tài khoản thực qua một lần hồi hạn mức.

## V5.3.2
[x] Nút ngôi sao thay Today, hiệu ứng rê chuột và bấm
[x] Bảng tác vụ: tìm kiếm, sắp xếp, RAM (GB), End task, cuộn
[ ] CHƯA chạy thử trên Windows thật (mới build được)
[x] Bảng bung ra và thu về ngôi sao; sao xoay; dòng trượt ra khi End task; logo app
[x] Bấm lời chào khi bảng sao đang mở sẽ chuyển thẳng sang Pill

# SmoothPet V5.3.1 · TODO và kiểm thử

## Bản sửa giao diện và Pill

- [x] Giữ lớp nội dung bám theo tọa độ khung kính trong suốt chuyển cảnh. Tránh hai hiệu ứng cùng ghi vị trí, thu hồi trang cũ khi chuyển nhanh và bỏ hiệu ứng thoát đã lỗi thời khi mở lại bảng.
- [x] Đồng bộ bảng nhận phím với bảng phía trên khi Settings vẫn hiện phía sau. Bổ sung đường dẫn vào chọn địa điểm nếu thiếu dữ liệu thời tiết.
- [x] Pill có thẻ Hôm nay, thao tác phụ theo ngữ cảnh, mở Công cụ bằng nhấp phải mũi tên, chuyển thẻ bằng Shift + lăn chuột, cuộn tiêu đề, phím số hoặc Ctrl+Tab.
- [x] Phân trang danh sách cửa sổ bằng chuột, thêm 5 phút cho đồng hồ, sao chép tin báo và thao tác với dòng Tiến độ. Giữ lựa chọn ẩn tiêu đề khi hiển thị chi tiết mới.
- [x] Chỉ vẽ lại thẻ Hub khi nội dung liên quan thay đổi. Giảm truy vấn tài nguyên khi không xem thẻ Cửa sổ. Giữ Pill gọn để tránh xô lệch vị trí khi mở Quick.
- [x] Cập nhật phiên bản trong tệp EXE, Giới thiệu và thông tin bản cài. Giữ PetCursor 0.3.0-smooth.53 từ V5.3.

## Kết quả trên Windows x64

- [x] Smooth có 515 bài kiểm thử mặc định đạt, 0 thất bại. Chạy riêng thêm 3 trong 10 bài mặc định bỏ qua. PetCursor giữ nguyên tệp nhị phân và mã nguồn. Nhật ký 139 bài của PetCursor thuộc lần build V5.3.
- [x] Trước khi sửa, 6/7 mẫu đánh dấu lớp nội dung sai vị trí. Sau khi sửa, cùng chuỗi đạt 7/7. Bài mở rộng dùng điểm đánh dấu gắn trên lớp nội dung và đọc lại màu tại tâm bảng qua Windows sau chuyển cảnh.
- [x] Ba lượt kiểm tra cuối, mỗi lượt 48 mẫu đúng vị trí và 144 thao tác chuyển bảng nhanh. Có thử ở cạnh trên và dưới, kích thước 77%, Prism 5%, mở từ đảo và bảng nổi, giảm chuyển động, Settings phía sau, 6 thẻ Hub, Quick, Wi-Fi, Bluetooth, âm thanh, nguồn, thời tiết, Home, Start và Pill thu gọn. Kiểm tra chuyển thẻ bằng vùng nhấp, phím 6 và hai nấc cuộn nhỏ trên tiêu đề.
- [x] Thử mở, thu nhỏ và khôi phục Settings, đổi chiều dài đảo, nhập và hủy IME tiếng Việt. Pet Bar ngoài màn hình đạt 59,99 FPS qua 180 khoảng, p95 17,10 ms. Đây là phép đo Pet Bar, chưa đo FPS thực tế của chuyển cảnh Hub.

## Cần tiếp tục theo dõi

- [ ] Một lượt trước đó trên cùng bản build có 1/48 mẫu không thấy dấu ở Pill thu gọn. Các lượt độc lập tiếp theo không lặp lại lỗi. Nhật ký giữ cả lượt này trong checks/windows-tests.txt. Điểm đánh dấu đo vị trí lớp, chưa chứng minh từng khung hình hay từng nhãn đều đúng.
- [ ] Thử lâu với nhiều màn hình khác DPI, đổi màn hình chính, ngủ và mở máy lại, game toàn màn hình, trình phát và các cửa sổ chạy quyền cao.
- [ ] Xác minh trọn luồng với thiết bị Bluetooth thật, mạng Wi-Fi, thông báo và tài khoản lịch thực. Kiểm thử vừa rồi không đổi kết nối, không cài đè và không thay đổi tự khởi động.
- [ ] Thử phím tắt hệ thống và tác vụ đăng nhập ở chế độ thay thế thanh tác vụ trong phiên độc lập. Bảy bài chưa chạy gồm WSL, hai bài taskbar, danh sách game, khay ngoài, mở PetCursor tích hợp trên desktop và sắp xếp cửa sổ thật.

## Các chức năng giữ lại từ V5.3

- [x] General có Normal, Fast Startup và Priority Startup. Trì hoãn các tác vụ phụ sau lần vẽ thanh đầu ở chế độ Priority.
- [x] Khi rảnh, PetCursor chọn ngủ hoặc ghé một trong năm vị trí khả dụng. Kết thúc chuyến tự động sau khoảng 8,5 giây, rồi trở về nghỉ. Có lệnh Visit và phản hồi từ đảo.
- [x] 17 nhân vật PetCursor, trong đó có 6 lựa chọn chó và đàn cá. Đốm Dalmatian theo thân và chân. Phòng chó, bể cá, thanh cỡ phòng 50–120%, mặc định 80%.
- [x] 9 loại bóng với ma sát, nảy, xoay và thao tác hất, ném, đuổi hoặc đẩy.
- [x] 22 mẫu trên đảo với hai kiểu vẽ, 16 nền, nhóm 1–3 thú. Tách thao tác, mức no và vui theo từng ô. Nhóm chơi bóng và tự thức sau giấc ngủ 20–30 giây.
- [x] Pet Evolution lưu XP chung, mở khăn, sao, nhảy đôi và Moon coat. Pet Emotion phản ứng với nhạc, pin yếu và mã thoát của tác vụ build nhận diện được. Pet Weather theo thời tiết từ vị trí đã chọn.
- [x] Chuyển cảnh bảng từ thanh, thu nhỏ và khôi phục Settings. Giảm chuyển động theo cấu hình, giới hạn vùng cần vẽ, điều chỉnh nhịp lúc nghỉ.
- [x] Tạo bản x64, mã nguồn, tài liệu, ảnh xem trước và gói cập nhật PetCursor riêng. Thử cài và hoàn tác gói PetCursor trên bản sao tạm.


# PetCursor cho SmoothPet V5

## Dành cho người phát triển PetCursor

Giữ một kho riêng cho cat-cursor-main và tích hợp phần kết nối của V5 một lần. Chế độ độc lập vẫn có menu riêng. Với bản tích hợp, giữ các tham số --smooth-bridge, --smooth-info và trường protocol bằng 1 cho các thay đổi tương thích. Đổi version ở phần mô tả bản phát hành cho mỗi bản mới.

Chạy lệnh sau tại thư mục chứa bản build của PetCursor, giấy phép và PetCursor-Manager.exe. Công cụ đọc --smooth-info của chính bản build cục bộ. Chỉ chạy lệnh đóng gói với mã do bạn kiểm soát.

    .\PetCursor-Manager.exe --pack .\PetCursor.exe .\PetCursor-LICENSE.txt .\PetCursor-win64.zip

Gói chứa PetCursor.exe, PetCursor-LICENSE.txt, manifest.json. Chia sẻ ZIP qua nguồn tin cậy. Gửi kèm SHA-256 của cả gói qua kênh tin cậy độc lập nếu có thể. Bản này chưa ký mã. Mã băm bên trong gói giúp phát hiện lỗi tệp, không xác thực tác giả.

## Dành cho người phát triển Smooth

Tắt Enable PetCursor và chờ tiến trình kết thúc. Mở PetCursor-Manager.exe cạnh bản smooth.exe đang sử dụng rồi chọn gói. Có thể tạo PetCursor-Source.txt cạnh công cụ gồm một dòng duy nhất là đường dẫn tuyệt đối tới thư mục đồng bộ chứa PetCursor-win64.zip hoặc tới chính gói ZIP. Lần sau chỉ việc mở công cụ và xác nhận. Công cụ không tự tải bản mới trên Internet.

Để kiểm tra mã SHA-256 từ người phát hành, thay SHA256_64_KY_TU bằng giá trị thực khi dùng lệnh sau.

    .\PetCursor-Manager.exe --install .\PetCursor-win64.zip SHA256_64_KY_TU

Bật lại Enable PetCursor, kiểm tra dòng phiên bản và thử thay đổi nhân vật. Nếu gặp lỗi, tắt Enable PetCursor rồi chạy lệnh bên dưới để khôi phục bản trước lưu trong PetCursor.previous.zip. Bản sao chỉ có sau khi thay một bản đang tồn tại bằng bản khác.

    .\PetCursor-Manager.exe --rollback

## Giao thức 1

Smooth mở PetCursor.exe --smooth-bridge. stdin chứa từng dòng UTF-8. Dòng đầu là JSON cấu hình tạo bởi hàm settings trong cursor.rs, các dòng JSON sau áp dụng trực tiếp. EOF hoặc lệnh quit yêu cầu thoát. Các lệnh văn bản hiện có bao gồm room, groom, meow, visit và scene. Dòng scene chứa mức năng lượng 0/1/2, sau đó là ba cặp x y theo pixel vật lý cho cửa sổ, thanh và đảo. Giá trị x bằng -2147483648 là không có vị trí. Giữ stdout cho thông điệp điều khiển và ghi nhật ký ra stderr.

PetCursor trả về hello kèm JSON mô tả năng lực, shortcut kèm phím tắt, applied sau khi áp dụng cấu hình và play island khi đã đến đảo. --smooth-info trả JSON mô tả rồi thoát. Kiểm thử bằng lệnh --smooth-info trước khi gửi.

Ví dụ cấu trúc được V5 nhận diện

    {"protocol":1,"version":"0.3.0-smooth.542","options":[{"key":"bounce","label":"Ball rebound","choices":["Soft","Normal","Springy"],"default":1}]}

Smooth tạo tối đa 16 nhóm mỗi nhóm 2–4 lựa chọn. Tên key dùng ký tự ASCII chữ, số, dấu gạch dưới và dài tối đa 32 ký tự. Nhãn dài tối đa 36, mỗi lựa chọn tối đa 14 ký tự. default là chỉ số bắt đầu từ 0. Smooth lưu key với tiền tố pc_ và gửi giá trị trong extras không có tiền tố. Giữ nguyên nghĩa và thứ tự các lựa chọn khi nâng cấp. Thay đổi kết xuất, vật lý hoặc lựa chọn kiểu này có thể phát hành riêng. Nếu cần kiểu điều khiển mới, thêm nút tùy biến vào Smooth hoặc đổi giao thức, kiểm thử và phát hành hai phía cùng nhau.

V5.4.2 gửi pet_variant (11 Corgi, 12 Dalmatian, 13 Husky, 14 Coral Reef, 15 Beagle, 16 Samoyed, 17 Sea Turtle, 18 Jellyfish, 19 Octopus, 20 Manta Ray, 21 Pufferfish, 22 Clownfish, 23 Blue Tang, 24 Bannerfish, 25 Lagoon), toy_variant (5 Marble, 6 Rubber, 7 Football, 8 Star) và room_size (50–120, mặc định 80). Dòng scene nhận 7 hoặc 11 số. Hai cặp tọa độ bổ sung dành cho Pill và cụm trạng thái. PetCursor 0.3.0-smooth.542 công bố capabilities gồm characters (26), toys, room_size và scene_points. Smooth giữ danh sách nhân vật, bóng và khoảng cỡ phòng trong mã giao diện. Muốn thêm loại ngoài danh sách phải cập nhật phía Smooth. Các tùy chọn dạng options được tạo động sau hello.

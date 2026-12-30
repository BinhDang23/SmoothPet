<p align="center"><img src="docs/images/banner.svg" width="100%" alt="SmoothPet · Pet Island, Pill Hub &amp; PetCursor for Windows 11"></p>

<h1 align="center">SmoothPet</h1>

<p align="center">Thanh tác vụ nổi cho Windows 11, nơi bạn vừa chơi với thú cưng vừa theo dõi công việc đang chạy.</p>
<p align="center">
  <a href="#start"><b>Dùng thử</b></a> ·
  <a href="#pets">Pet Island</a> ·
  <a href="#hub">Pill Hub</a> ·
  <a href="#limits">AI limits</a> ·
  <a href="#build">Biên dịch</a> ·
  <a href="README.md">English</a>
</p>

Ghim ứng dụng, đặt hẹn giờ và thả tệp lên Pill để lát nữa kéo sang cửa sổ khác. Khi biên dịch xong, những con vật trên thanh có thể nhảy lên mừng cùng bạn. SmoothPet phát triển từ [Smooth](https://github.com/fursonek/smooth), giao diện Windows viết bằng Rust, với **Pet Island** trên thanh và **PetCursor** đi theo con trỏ khi bạn bật tính năng này.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/prism-dark.png">
  <img src="docs/images/prism-light.png" width="100%" alt="Thanh Prism với ba chú mèo, trình phát nhạc, ứng dụng đã ghim và trạng thái pin">
</picture>

<a id="start"></a>
## Chạy thử bên cạnh thanh tác vụ Windows

Với Windows x64, bạn có thể tìm bản đóng gói ở [Releases](https://github.com/BinhDang23/SmoothPet/releases) hoặc [biên dịch từ mã nguồn](#build). Nếu dùng bản ZIP, hãy giải nén cả thư mục và để `smooth.exe` cạnh `PetCursor.exe`.

Thoát bản Smooth đang chạy rồi mở PowerShell trong thư mục ứng dụng và nhập

```powershell
.\smooth.exe --try
```

Chế độ thử giữ thanh tác vụ và các phím tắt của Windows. Khi muốn chuyển sang SmoothPet, chọn **Settings → About → Quit** để thoát phiên thử rồi mở `smooth.exe` bình thường. Nhấp bánh răng để mở cài đặt hoặc nhấp phải để vào thẳng trang thú cưng.

<a id="pets"></a>
## Những người bạn trên thanh tác vụ

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="docs/images/pet-snow.png">
    <img src="docs/images/party.webp" width="78%" alt="Beagle, Samoyed và vịt uyên ương chơi bóng trên Pet Island">
  </picture>
</p>

Vào **Thú cưng → Pet Party** và chọn một, hai hoặc ba con. Phối 22 ngoại hình với 16 phông nền. Thử cảnh hồ trăng với nét vẽ Smooth, đổi sang Pixel hoặc bật **Pet Weather** để cảnh thay đổi theo địa điểm bạn đặt trong Thời tiết và tài khoản.

Nhấp vào phần đảo của từng con. Khi có ba con, mỗi con nhận thao tác trên một phần ba chiều dài đảo.

| Một lần | Hai lần | Ba lần | Bốn lần | Năm lần · 60 XP |
| :---: | :---: | :---: | :---: | :---: |
| Vuốt ve | Cho ăn | Ném len | Nhảy múa | Nhảy đôi |

Mỗi chuỗi nhấp cộng **3 XP** cho cả đảo. Mốc 30 XP mở khăn quàng, 60 XP mở ngôi sao và nhảy đôi, 90 XP mở bộ lông Moon. Bật **Pet Emotion** để thú nhún theo nhạc, báo pin yếu và phản ứng với kết quả biên dịch mà Live Activities nhận diện được.

<details>
<summary><b>So sánh Pixel và Smooth</b></summary>

<p align="center"><img src="docs/images/pet-pixel.png" width="49%" alt="Pixel · Aurora"> <img src="docs/images/pet-snow.png" width="49%" alt="Smooth · Snow"></p>

Với ba con, hãy thử chiều dài 280 px. Bật bong bóng lời thoại rồi nhấp phải lên thú để xem độ no và mức vui vẻ.
</details>

### Đưa thú cưng ra màn hình

Bật **Cài đặt PetCursor → Bật PetCursor** rồi chọn một trong 17 nhân vật, từ Corgi, thỏ đến đàn năm chú cá. Kéo rồi thả một trong chín loại bóng. Bi lăn xa hơn, còn bóng cao su nảy cao hơn.

<p align="center"><img src="docs/images/kennel.png" width="49%" alt="Phòng chó minh họa ba giống chó"> <img src="docs/images/aquarium.png" width="49%" alt="Năm chú cá trong bể"></p>

Hình phòng chó minh họa ba giống để bạn so sánh. Mỗi lần PetCursor hiển thị một thú hoặc một đàn cá. Chọn **Preview → Test room** để xem phòng trong 15 giây và kéo thanh chỉnh kích thước.

Khi bật **Interactive Pet World**, thú có thể ngủ, ghé đảo hoặc ngồi trên mép cửa sổ lúc bạn ngừng di chuột. Muốn mời thú đến ngay, hãy hiện đảo trên màn hình chính rồi chọn **Play together → Visit** khi thú đang ở ngoài phòng.

<a id="hub"></a>
## Sáu thẻ trong Pill Hub

Giữ <kbd>Shift</kbd> rồi lăn chuột trên Pill để chuyển giữa **Hiện tại**, **Cửa sổ**, **Công cụ**, **Tin báo**, **Tiến độ** và **Hôm nay**. Khi Hub mở, nhấn <kbd>1</kbd> đến <kbd>6</kbd> để chọn thẻ. Lăn chuột trên Pill thu gọn để chỉnh âm lượng.

<p align="center">
  <picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/live-dark.png"><img src="docs/images/live-light.png" width="49%" alt="Thẻ Tiến độ theo dõi tải xuống, biên dịch, giải nén và cài đặt"></picture>
  <picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/today-dark.png"><img src="docs/images/today-light.png" width="49%" alt="Thẻ Hôm nay với thời tiết, lịch họp và việc cần làm"></picture>
</p>

- **Tiến độ** theo dõi các lượt tải, biên dịch, giải nén và cài đặt được nhận diện. Phần trăm xuất hiện khi có dữ liệu tiến độ. Tác vụ quá ngắn có thể kết thúc giữa hai lần kiểm tra.
- **Hôm nay** đặt cuộc hẹn tiếp theo cạnh thời tiết và việc cần làm. Bạn có thể đánh dấu hoàn thành ngay trong Hub.
- **Ngôi sao tác vụ** mở danh sách ứng dụng đang chạy để tìm kiếm và xem mức dùng RAM. Hãy lưu công việc trước khi chọn **End task** vì thao tác này đóng ngay các tiến trình cùng tên.

<a id="limits"></a>
## Tuần này còn bao nhiêu lượt?

Mở **Cài đặt → Hạn mức AI → Kiểu hiển thị**. Chọn nguồn khả dụng như Codex, Claude Code hoặc T3 Code, hoặc dùng tệp JSON hay nguồn HTTPS. Mỗi tài khoản có thời điểm đặt lại riêng. Các hình dưới đây dùng dữ liệu minh họa.

| Vòng kép | Cục pin |
| :---: | :---: |
| ![Session and week](docs/images/limits-rings.png) | ![Twenty cells per limit](docs/images/limits-cells.png) |
| **Bình lỏng** | **Mèo canh giờ** |
| ![Liquid levels](docs/images/limits-glass.png) | ![Cat following session allowance](docs/images/limits-cat.png) |

Mèo theo dõi **hạn mức đầu tiên** của từng tài khoản. Khi còn trên 50%, mèo chạy. Khi còn ít hơn, mèo đi chậm và đến 10% trở xuống thì ngủ.



## Tùy chỉnh góc làm việc

Thử **Bar → Glass & colour → Prism**, đặt độ đục ở 72 và ánh phản chiếu ở 85. Trong **Dynamic Themes**, chọn đổi màu theo hình nền, thời gian hoặc ứng dụng đang dùng. Bạn cũng có thể đưa thanh lên trên, bật tự ẩn hoặc kéo một đảo sang đầu bên kia.

Trong **Cài đặt nhanh**, bấm loa để tắt hoặc bật lại âm thanh ở mức cũ. Khi bật hiển thị phần trăm, số nằm ngay trong biểu tượng pin.

<p align="center"><img src="docs/images/battery-full.png" width="32%" alt="100%"><img src="docs/images/battery-medium.png" width="32%" alt="43%"><img src="docs/images/battery-low.png" width="32%" alt="12%"></p>

<details>
<summary><b>Cài đặt nhanh và bộ trộn âm lượng</b></summary>

<p align="center"><img src="docs/images/quick.png" width="49%" alt="Quick settings"> <img src="docs/images/mixer.png" width="49%" alt="Volume mixer"></p>

Nhấp mũi tên cạnh thanh âm lượng để chỉnh từng ứng dụng. Chọn các ô thường dùng trong **Cài đặt → Cài đặt nhanh**.
</details>

<details>
<summary><b>Chia màn hình và lưu bố cục</b></summary>

Trong **Ứng dụng và cửa sổ → Smart Window Manager**, lưu bố cục trước khi thử Halves, Thirds, Grid hoặc Focus. Bật Snap zones, giữ <kbd>Shift</kbd> rồi kéo thanh tiêu đề. Thả chuột trước để đặt cửa sổ vào vùng hoặc nhấn <kbd>Esc</kbd> để hủy. Restore layout khôi phục vị trí các cửa sổ còn mở.
</details>

<details>
<summary><b>Phím tắt</b></summary>

Khi dùng chế độ thường, chọn nhóm phím muốn bật trong **Cài đặt → Phím tắt**.

| Phím | Thao tác |
| --- | --- |
| <kbd>Win</kbd> | Tìm ứng dụng, tệp, tính toán hoặc gõ `timer 10` |
| <kbd>Win</kbd> + <kbd>1</kbd> … <kbd>9</kbd> | Chuyển ứng dụng đã ghim. Giữ thêm Shift để mở cửa sổ mới |
| <kbd>Alt</kbd> + <kbd>Tab</kbd> | Chuyển cửa sổ và gõ để lọc |
| <kbd>Win</kbd> + <kbd>A</kbd> / <kbd>N</kbd> / <kbd>B</kbd> | Cài đặt nhanh / thông báo / khay hệ thống |
| <kbd>Win</kbd> + <kbd>V</kbd> | Tìm trong lịch sử sao chép khi đã bật |
| <kbd>Win</kbd> + <kbd>Ctrl</kbd> + <kbd>V</kbd> | Đầu ra âm thanh và bộ trộn |
| <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>M</kbd> | Ẩn hoặc hiện PetCursor. Nếu trùng phím, dùng tổ hợp hiện trong cài đặt |

</details>

## Khởi động và khôi phục

Trong **Chung → Chế độ khởi động**, Thông thường dùng mục khởi động của Windows. Khởi động nhanh chạy khi đăng nhập và chờ Explorer. Khởi động ưu tiên nâng mức ưu tiên của Smooth và lên lịch tải PetCursor, Live Activities, thời tiết và lịch sau khi thanh xuất hiện. Chọn một chế độ sẽ bật tự chạy. Tắt **Khởi động cùng Windows** để dừng tự chạy.

Thoát bằng **Cài đặt → Giới thiệu → Thoát**. Nếu cần khôi phục thanh tác vụ Windows thủ công, mở PowerShell tại thư mục ứng dụng và chạy lần lượt hai lệnh sau.

```powershell
.\smooth.exe --quit
.\smooth.exe --restore
```

Khi nâng cấp, hãy dùng bản phát hành của SmoothPet. Trình cập nhật Smooth gốc trong mục Giới thiệu có thể thay thế bản tùy chỉnh này.

### Dữ liệu và quyền riêng tư

Cài đặt nằm ở `%LOCALAPPDATA%\Smooth\config.toml` trừ khi bạn đặt `SMOOTH_HOME`. Smooth và SmoothPet mặc định dùng chung thư mục dữ liệu, nên hãy sao lưu trước khi chuyển bản. Kiểm tra lịch sử sao chép trong **Quyền riêng tư** và nguồn dữ liệu trong **Hạn mức AI**. Thời tiết, lịch trực tuyến và nguồn từ xa cần kết nối mạng.

<a id="build"></a>
## Biên dịch từ mã nguồn

Cài Rust stable x64, Cargo và bộ liên kết Windows tương ứng. Từ thư mục gốc của repo, mở PowerShell để biên dịch Smooth và PetCursor.

```powershell
$env:CARGO_TARGET_DIR = Join-Path $PWD 'target'
cargo build --release --locked --manifest-path smooth/Cargo.toml -p smooth-shell
cargo build --release --locked --manifest-path cat-cursor-main/Cargo.toml -p cat-app --features eco
Copy-Item .\target\release\cat-cursor.exe .\target\release\PetCursor.exe
.\target\release\smooth.exe --try
```

Mã nguồn Smooth nằm trong [smooth/](smooth/), PetCursor nằm trong [cat-cursor-main/](cat-cursor-main/). Hai ứng dụng trao đổi cài đặt và sự kiện qua [giao thức kết nối](PETCURSOR-BRIDGE.md). Khi báo lỗi, hãy ghi phiên bản Windows, tỷ lệ hiển thị và các bước tái hiện. [Báo lỗi trên GitHub](https://github.com/BinhDang23/SmoothPet/issues).

## Ghi công và giấy phép

SmoothPet là dự án độc lập phát triển từ [fursonek/smooth](https://github.com/fursonek/smooth). Phần giao diện Windows đã chỉnh sửa dùng [GPL-3.0](LICENSE). Các thư viện motion, shapes và compose cho phép chọn MIT hoặc Apache-2.0. PetCursor của aria dùng [giấy phép MIT](cat-cursor-main/LICENSE). Dữ liệu thời tiết do [Open-Meteo](https://open-meteo.com/) cung cấp theo [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).

<p align="center"><a href="#start">Dùng thử</a> · <a href="https://github.com/BinhDang23/SmoothPet">SmoothPet</a> · <a href="README.md">English</a></p>

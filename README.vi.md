<a id="top"></a>

<p align="center"><img src="docs/images/aurora.svg" width="100%" alt="SmoothPet · Windows 11"></p>

<p align="center">Thanh tác vụ nổi cho Windows 11, nơi bạn vừa chơi với thú cưng vừa theo dõi công việc đang chạy.</p>

<p align="center"><a href="#start">Dùng thử</a>　·　<a href="#gallery">Khám phá</a>　·　<a href="#build">Biên dịch</a>　·　<a href="https://github.com/BinhDang23/SmoothPet/releases">Releases</a>　·　<a href="README.md">English</a></p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/prism-dark.png">
  <img src="docs/images/prism-light.png" width="100%" alt="Thanh Prism với ba chú mèo, trình phát nhạc, ứng dụng đã ghim và trạng thái pin">
</picture>

<a id="changes"></a>

## Mới trong V5.4.2

Kéo cạnh hoặc góc Cài đặt để chỉnh kích thước. Khi Pill hiện thông báo, tiến độ cài đặt hay ảnh chụp, ngôi sao vàng vẫn mở Tác vụ và mũi tên vẫn mở Hub.

<p align="center"><img src="docs/images/pill-toast-vi.png" width="59%" alt="Thông báo"> <img src="docs/images/pill-shot-vi.png" width="39%" alt="Kéo ảnh chụp từ Pill"></p>

[Thú cưng trên thanh](#pets)　·　[PetCursor](#cursor)　·　[Pill và Cài đặt](#changes)　·　[Khám phá](#gallery)

<a id="start"></a>
## Dùng thử SmoothPet

Với Windows x64, bạn có thể tìm bản đóng gói ở [Releases](https://github.com/BinhDang23/SmoothPet/releases) hoặc [biên dịch từ mã nguồn](#build). Nếu dùng bản ZIP, hãy giải nén cả thư mục và để `smooth.exe` cạnh `PetCursor.exe`.

Thoát bản Smooth đang chạy rồi mở PowerShell trong thư mục ứng dụng và nhập

```powershell
.\smooth.exe --try
```

Chế độ thử giữ thanh tác vụ và các phím tắt của Windows. Khi muốn chuyển sang SmoothPet, chọn **Settings → About → Quit** để thoát phiên thử rồi mở `smooth.exe` bình thường. Nhấp bánh răng để mở cài đặt hoặc nhấp phải để vào thẳng trang thú cưng.

<details>
<summary>Kiểm tra tệp tải về trước khi mở</summary>

Trong thư mục tải về, chạy một trong hai lệnh sau bằng PowerShell tùy gói đã chọn.

~~~powershell
Get-FileHash .\SmoothPet_Setup.exe -Algorithm SHA256
Get-FileHash .\SmoothPet-V5.4.2-win64.zip -Algorithm SHA256
~~~

So sánh đủ 64 ký tự với dòng cùng tên trong **SHA256SUMS.txt** của bản phát hành từ nguồn tin cậy. Nếu khác, dừng cài và tải lại. Bên trong thư mục ứng dụng cũng có mã kiểm tra ba tệp EXE của bản phát hành. Sau khi cập nhật riêng một thành phần, hãy đối chiếu với mã của phiên bản mới.

SHA-256 giúp xác minh tệp. Để quét phần mềm độc hại, chọn tệp và dùng Microsoft Defender hoặc phần mềm chống virus của bạn.

</details>

<a id="gallery"></a>

## Khám phá thanh SmoothPet

Thả tệp lên Pill để lát nữa kéo sang cửa sổ khác, hoặc nhấp hai lần vào thú cưng để cho ăn. Bấm vào từng mục để mở hoặc thu gọn.

<a id="pets"></a>

## Pet Bar · Chọn bạn cùng chơi

Nhấp phải bánh răng trên thanh để vào **Thú cưng**. Bật đảo và chọn vị trí. Với **Pet Party → Trio**, thử chiều dài **330 px** để cả ba có chỗ chơi. Mỗi cột dưới đây dùng một kiểu vẽ khác nhau.

| Smooth | Pixel |
|:---:|:---:|
| <picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/images/bar-sakura.png"><img src="docs/images/bar-sakura.webp" width="100%" alt="Sakura · Vuốt ve"></picture><br>**Sakura · Vuốt ve** | <picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/images/bar-neon.png"><img src="docs/images/bar-neon.webp" width="100%" alt="Phố đêm · Nhảy múa"></picture><br>**Phố đêm · Nhảy múa** |
| <picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/images/bar-winter.png"><img src="docs/images/bar-winter.webp" width="100%" alt="Tuyết · Chơi cuộn len"></picture><br>**Tuyết · Chơi cuộn len** | <picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/images/bar-lagoon.png"><img src="docs/images/bar-lagoon.webp" width="100%" alt="Đầm xanh · Nhảy đôi"></picture><br>**Đầm xanh · Nhảy đôi** |

<details>
<summary><b>🐾 Cử chỉ, cấp độ và thời tiết trên đảo</b></summary>

Chọn **Solo**, **Duo** hoặc **Trio** rồi đặt ngoại hình cho từng vị trí. Có 22 ngoại hình, 16 phông nền và hai kiểu vẽ. Kéo **Chiều dài** từ 128 đến 440 px. Điều chỉnh tốc độ đi bộ từ 30% đến 220% và thời gian chờ trước khi ngủ từ 5 đến 120 giây.

Khi bật **Pet Weather**, đảo dùng thời tiết của địa điểm đã chọn trong **Thời tiết và tài khoản**. Tắt tùy chọn này để giữ cảnh bạn chọn. Cấu hình mới mặc định tắt Pet Weather.

Nhấp vào phần đảo của từng con. Khi có ba con, mỗi con nhận thao tác trên một phần ba chiều dài đảo.

| Một lần | Hai lần | Ba lần | Bốn lần | Năm lần · 60 XP |
| :---: | :---: | :---: | :---: | :---: |
| Vuốt ve | Cho ăn | Ném len | Nhảy múa | Nhảy đôi |

Mỗi chuỗi nhấp cộng **3 XP** cho cả đảo. Mốc 30 XP mở khăn quàng, 60 XP mở ngôi sao và nhảy đôi, 90 XP mở bộ lông Moon. Bật **Pet Emotion** để thú nhún theo nhạc, báo pin yếu và phản ứng với kết quả biên dịch mà Live Activities nhận diện được.

<p align="center"><img src="docs/images/pet-pixel.png" width="49%" alt="Pixel · Aurora"> <img src="docs/images/pet-snow.png" width="49%" alt="Smooth · Snow"></p>

Với ba con, hãy thử chiều dài 280 px. Bật bong bóng lời thoại rồi nhấp phải lên thú để xem độ no và mức vui vẻ.

<p align="center"><img src="docs/images/settings-pet-vi.png" width="78%" alt="Cài đặt thú cưng"></p>

</details>

<a id="cursor"></a>

## PetCursor · Bạn đồng hành theo con trỏ

Bật **Cài đặt PetCursor → Bật PetCursor**, rồi chọn một trong 26 nhân vật hoặc nhóm. Thử **Coral Reef** để cá hề, cá đuôi gai xanh và cá cờ cùng bơi, hoặc **Lagoon** để gặp cả năm sinh vật trong hình bên phải.

| Động tác riêng của ba loài | Lagoon |
|:---:|:---:|
| <picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/images/marine.png"><img src="docs/images/reef-tricks.webp" width="100%" alt="Sứa, bạch tuộc và cá nóc"></picture> | <picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/images/marine.png"><img src="docs/images/reef-lagoon.webp" width="100%" alt="Năm bạn cùng bơi"></picture> |

Hình bên trái ghép ba lựa chọn để so sánh. Trong ứng dụng, mỗi lần bạn chọn một loài hoặc một nhóm.

<details>
<summary><b>🐠 Thử các cử chỉ dưới nước</b></summary>

| Thao tác | Phản ứng |
| --- | --- |
| Nhấp trái | Từng con đón viên thức ăn. Khi ăn xong, đốm sáng bung ra quanh miệng. |
| Nhấp đúp trái | Trái tim nổi lên trên đàn cá. |
| Nhấp phải | Coral Reef xoay đội hình. Lagoon lượn sóng quanh bạch tuộc. |
| Giữ một nút | Lặp lại động tác của nút đó. Thả nút để kết thúc sau nhịp hiện tại. |
| Cuộn lên hoặc xuống | Tạo dòng nước và bọt khí đổi hướng theo con lăn. |

Khi chọn từng loài, thử nhấp phải để xem **Blue Tang** bơi hình số tám, **Clownfish** lượn vòng hoặc **Bannerfish** nghiêng mình. Rùa thu chân vào mai, sứa phát sáng, bạch tuộc phun mực, cá đuối lượn nghiêng và cá nóc phồng lên.

Trong phần xem trước, chọn **Biểu diễn dưới nước → Xem** để thử động tác chuột phải. Thử các thao tác khác trên vùng trống an toàn vì ứng dụng dưới con trỏ vẫn nhận cú nhấp và cuộn. Bạn cũng có thể kéo rồi thả một trong chín loại bóng.

Để ưu tiên chuyển động mượt, đặt **FPS cơ bản** ở **60**, tắt **Tiết kiệm pin** và để chuyển động khi rảnh ở **Adaptive**. Chọn **100%** để thử trước. Nếu dùng máy yếu hoặc đang chơi game, giảm kích thước hoặc bật **Tiết kiệm pin** để giới hạn ở 15 FPS. Giảm âm lượng thú nếu bạn muốn tắt tiếng bọt nước.

<p align="center"><img src="docs/images/marine.png" width="626" alt="Bản xem trước tám loài của PetCursor trong hồ thủy sinh"></p>

<p align="center"><img src="docs/images/Reef-actions.png" width="340" alt="Cho cá ăn và bơi xoáy"></p>

</details>

<details>
<summary><b>🐕 Phòng thú, đồ chơi và cách di chuyển</b></summary>

| Tùy chỉnh | Cách thử |
|---|---|
| Nhân vật | Thử Corgi, Dalmatian, Husky, Beagle hoặc Samoyed. Ngoài chó còn có mèo, hamster, thỏ và ngỗng. |
| Phòng | Mở phần xem thử, chọn thử phòng trong 15 giây. Kéo kích thước phòng từ 50% đến 120%. |
| Bóng | Chọn một trong chín loại gồm len, bóng rổ, tennis, bóng biển, chấm bi, bi ve, cao su, bóng đá và ngôi sao. Chọn màu, cỡ và độ nảy rồi kéo thả bóng. |
| Con trỏ | Chọn tắt dấu chấm, tự động hoặc luôn hiện. Có thể chỉnh bán kính, viền và màu. |
| Chuyển động | Dùng độ lệch X/Y để đổi vị trí thú so với con trỏ. Chỉnh lực lò xo và độ giảm chấn để thay đổi cách thú đuổi theo. |
| Hiệu năng | Khi muốn đạt 60 FPS lúc di chuột, đặt FPS cơ bản ở 60 và tắt Tiết kiệm pin. Chế độ tiết kiệm giới hạn ở 15 FPS. |

<p align="center"><img src="docs/images/kennel.png" width="49%" alt="Phòng chó minh họa ba giống chó"> <img src="docs/images/aquarium.png" width="49%" alt="Đàn cá trong hồ Coral Reef"></p>

Hình phòng chó minh họa ba giống để bạn so sánh. Mỗi lần PetCursor hiển thị một thú hoặc một đàn cá. Chọn **Preview → Test room** để xem phòng trong 15 giây và kéo thanh chỉnh kích thước.

Khi bật **Interactive Pet World**, thú có thể ngủ, ghé đảo hoặc ngồi trên mép cửa sổ lúc bạn ngừng di chuột. Muốn mời thú đến ngay, hãy hiện đảo trên màn hình chính rồi chọn **Play together → Visit** khi thú đang ở ngoài phòng.

</details>

### Kéo Cài đặt và sử dụng Pill

Kéo cạnh để chỉnh chiều rộng hoặc chiều cao. Kéo góc để chỉnh cả hai. Kéo vùng trống trên tiêu đề để di chuyển cửa sổ. Trong cùng phiên Smooth, kích thước bạn chọn được giữ khi đổi trang và khi thu nhỏ rồi mở lại. Thanh **Kích thước** ở mục Chung điều chỉnh tỷ lệ toàn giao diện.

Trong **Tiện ích → Pill**, bật **Điều khiển** và **Hoạt động thứ hai** để hiện cả hai nút. Bấm sao vàng để xem Tác vụ, bấm mũi tên để mở Hub, hoặc nhấp phải mũi tên để mở Công cụ. Khi vừa chụp màn hình, kéo hình thu nhỏ sang ứng dụng đích.

<p align="center"><img src="docs/images/compact-vi.png" width="41%" alt="Cài đặt thu gọn"> <img src="docs/images/cursor-vi.png" width="57%" alt="Cài đặt mở rộng"></p>

<a id="hub"></a>

<details>
<summary><b>🎛️　Pill Hub　·　Sáu thẻ và tiến độ tác vụ</b></summary>

Giữ <kbd>Shift</kbd> rồi lăn chuột trên Pill để chuyển giữa **Hiện tại**, **Cửa sổ**, **Công cụ**, **Tin báo**, **Tiến độ** và **Hôm nay**. Khi Hub mở, nhấn <kbd>1</kbd> đến <kbd>6</kbd> để chọn thẻ. Lăn chuột trên Pill thu gọn để chỉnh âm lượng.

<p align="center"><picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/images/hub-vi.png"><img src="docs/images/tour-vi.webp" width="65%" alt="Hiện tại, cửa sổ, công cụ, tin báo, tiến độ và hôm nay"></picture></p>

<p align="center">
  <picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/live-dark.png"><img src="docs/images/live-light.png" width="49%" alt="Thẻ Tiến độ theo dõi tải xuống, biên dịch, giải nén và cài đặt"></picture>
  <picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/today-dark.png"><img src="docs/images/today-light.png" width="49%" alt="Thẻ Hôm nay với thời tiết, lịch họp và việc cần làm"></picture>
</p>

- **Tiến độ** theo dõi các lượt tải, biên dịch, giải nén và cài đặt được nhận diện. Phần trăm xuất hiện khi có dữ liệu tiến độ. Tác vụ quá ngắn có thể kết thúc giữa hai lần kiểm tra.
- **Hôm nay** đặt cuộc hẹn tiếp theo cạnh thời tiết và việc cần làm. Bạn có thể đánh dấu hoàn thành ngay trong Hub.
- **Ngôi sao tác vụ** mở danh sách ứng dụng đang chạy để tìm kiếm và xem mức dùng RAM. Hãy lưu công việc trước khi chọn **End task** vì thao tác này đóng ngay các tiến trình cùng tên.

</details>

<details>
<summary><b>🌤️　Trang chủ, thời tiết và tìm kiếm</b></summary>

<p align="center"><img src="docs/images/home-vi.png" width="36%" alt="Trang chủ"> <img src="docs/images/weather-vi.png" width="58%" alt="Dự báo thời tiết"></p>

Mở Tìm kiếm và nhập `timer 10` để hẹn giờ mười phút.

<p align="center"><img src="docs/images/search-vi.png" width="82%" alt="Tìm kiếm"></p>

</details>

<details>
<summary><b>🎨　Prism, cài đặt nhanh và âm thanh</b></summary>

Thử **Bar → Glass & colour → Prism**, đặt độ đục ở 72 và ánh phản chiếu ở 85. Trong **Dynamic Themes**, chọn đổi màu theo hình nền, thời gian hoặc ứng dụng đang dùng. Bạn cũng có thể đưa thanh lên trên, bật tự ẩn hoặc kéo một đảo sang đầu bên kia.

Trong **Cài đặt nhanh**, bấm loa để tắt hoặc bật lại âm thanh ở mức cũ. Khi bật hiển thị phần trăm, số nằm ngay trong biểu tượng pin.

<p align="center"><picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/images/battery-medium.png"><img src="docs/images/charge.webp" width="50%" alt="Pin ở mức 100%, 43% và 12%"></picture></p>

Nhấp mũi tên cạnh thanh âm lượng để chỉnh từng ứng dụng. Chọn các ô thường dùng trong **Cài đặt → Cài đặt nhanh**.

<p align="center"><picture><source media="(prefers-reduced-motion: reduce)" srcset="docs/images/quick-vi.png"><img src="docs/images/audio-vi.webp" width="55%" alt="Cài đặt nhanh và bộ trộn âm lượng"></picture></p>

[Cài đặt nhanh](docs/images/quick-vi.png) · [Bộ trộn](docs/images/mixer-vi.png)

</details>

<a id="limits"></a>

<details>
<summary><b>📊　Giới hạn AI　·　Bốn kiểu hiển thị</b></summary>

Mở **Cài đặt → Hạn mức AI → Kiểu hiển thị**. Chọn nguồn khả dụng như Codex, Claude Code hoặc T3 Code, hoặc dùng tệp JSON hay nguồn HTTPS. Mỗi tài khoản có thời điểm đặt lại riêng. Các hình dưới đây dùng dữ liệu minh họa.

**Trên thanh → Chỉ vòng** hiện một cặp vòng cho từng tài khoản. Vòng ngoài là ngày hoặc phiên khi thiếu hạn mức ngày. Vòng trong là tuần. Trắng khi còn đầy, vàng khi còn một nửa và đỏ khi còn tối đa 12%. Rê chuột để xem số liệu.

| Vòng kép | Cục pin |
| :---: | :---: |
| ![Session and week](docs/images/limits-rings.png) | ![Twenty cells per limit](docs/images/limits-cells.png) |
| **Bình lỏng** | **Mèo canh giờ** |
| ![Liquid levels](docs/images/limits-glass.png) | ![Cat following session allowance](docs/images/limits-cat.png) |

Mèo theo dõi **hạn mức đầu tiên** của từng tài khoản. Khi còn trên 50%, mèo chạy. Khi còn ít hơn, mèo đi chậm và đến 10% trở xuống thì ngủ.

</details>

<details>
<summary><b>⌨️　Bố cục cửa sổ và phím tắt</b></summary>

<p align="center"><img src="docs/images/switcher-vi.png" width="94%" alt="Chuyển cửa sổ"></p>

Trong **Ứng dụng và cửa sổ → Smart Window Manager**, lưu bố cục trước khi thử Halves, Thirds, Grid hoặc Focus. Bật Snap zones, giữ <kbd>Shift</kbd> rồi kéo thanh tiêu đề. Thả chuột trước để đặt cửa sổ vào vùng hoặc nhấn <kbd>Esc</kbd> để hủy. Restore layout khôi phục vị trí các cửa sổ còn mở.

Khi dùng chế độ thường, chọn nhóm phím muốn bật trong **Cài đặt → Phím tắt**.

| Phím | Thao tác |
| --- | --- |
| <kbd>Win</kbd> | Tìm ứng dụng, tệp, tính toán hoặc gõ `timer 10` |
| <kbd>Win</kbd> + <kbd>1</kbd> … <kbd>9</kbd> | Chuyển ứng dụng đã ghim. Giữ thêm Shift để mở cửa sổ mới |
| <kbd>Alt</kbd> + <kbd>Tab</kbd> | Vào Phím tắt chọn Cửa sổ, Tất cả tab hoặc Ứng dụng. Giữ Alt để nạp tab rồi gõ để lọc. App không chia sẻ tab vẫn hiện theo cửa sổ. |
| <kbd>Win</kbd> + <kbd>A</kbd> / <kbd>N</kbd> / <kbd>B</kbd> | Cài đặt nhanh / thông báo / khay hệ thống |
| <kbd>Win</kbd> + <kbd>V</kbd> | Tìm trong lịch sử sao chép khi đã bật |
| <kbd>Win</kbd> + <kbd>Ctrl</kbd> + <kbd>V</kbd> | Đầu ra âm thanh và bộ trộn |
| <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>M</kbd> | Ẩn hoặc hiện PetCursor. Nếu trùng phím, dùng tổ hợp hiện trong cài đặt |

</details>

<details>
<summary><b>⚙️　Khởi động, khôi phục và quyền riêng tư</b></summary>

Trong **Chung → Chế độ khởi động**, Thông thường dùng mục khởi động của Windows. Khởi động nhanh chạy khi đăng nhập và chờ Explorer. Khởi động ưu tiên nâng mức ưu tiên của Smooth và lên lịch tải PetCursor, Live Activities, thời tiết và lịch sau khi thanh xuất hiện. Chọn một chế độ sẽ bật tự chạy. Tắt **Khởi động cùng Windows** để dừng tự chạy.

Thoát bằng **Cài đặt → Giới thiệu → Thoát**. Nếu cần khôi phục thanh tác vụ Windows thủ công, mở PowerShell tại thư mục ứng dụng và chạy lần lượt hai lệnh sau.

```powershell
.\smooth.exe --quit
.\smooth.exe --restore
```

Giới thiệu kiểm tra `SmoothPet_Setup.exe` trên GitHub Releases của SmoothPet. Sao lưu cài đặt và lưu công việc trước khi xác nhận cài.

### Dữ liệu và quyền riêng tư

Cài đặt nằm ở `%LOCALAPPDATA%\Smooth\config.toml` trừ khi bạn đặt `SMOOTH_HOME`. Smooth và SmoothPet mặc định dùng chung thư mục dữ liệu, nên hãy sao lưu trước khi chuyển bản. Kiểm tra lịch sử sao chép trong **Quyền riêng tư** và nguồn dữ liệu trong **Hạn mức AI**. Thời tiết, lịch trực tuyến và nguồn từ xa cần kết nối mạng.

</details>

<a id="build"></a>

<details>
<summary><b>🛠️　Biên dịch từ mã nguồn</b></summary>

Cài Rust stable x64, Cargo và bộ liên kết Windows tương ứng. Từ thư mục gốc của repo, mở PowerShell để biên dịch Smooth và PetCursor.

```powershell
$env:CARGO_TARGET_DIR = Join-Path $PWD 'target'
cargo build --release --locked --manifest-path smooth/Cargo.toml -p smooth-shell
cargo build --release --locked --manifest-path cat-cursor-main/Cargo.toml -p cat-app --features eco
Copy-Item .\target\release\cat-cursor.exe .\target\release\PetCursor.exe
.\target\release\smooth.exe --try
```

Mã nguồn Smooth nằm trong [smooth/](smooth/), PetCursor nằm trong [cat-cursor-main/](cat-cursor-main/). Hai ứng dụng trao đổi cài đặt và sự kiện qua [giao thức kết nối](PETCURSOR-BRIDGE.md). Khi báo lỗi, hãy ghi phiên bản Windows, tỷ lệ hiển thị và các bước tái hiện. [Báo lỗi trên GitHub](https://github.com/BinhDang23/SmoothPet/issues).

</details>

<details>
<summary><b>📜　Ghi công và giấy phép</b></summary>

SmoothPet là dự án độc lập phát triển từ [fursonek/smooth](https://github.com/fursonek/smooth). Phần giao diện Windows đã chỉnh sửa dùng [GPL-3.0](LICENSE). Các thư viện motion, shapes và compose cho phép chọn MIT hoặc Apache-2.0. PetCursor của aria dùng [giấy phép MIT](cat-cursor-main/LICENSE). Dữ liệu thời tiết do [Open-Meteo](https://open-meteo.com/) cung cấp theo [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).

</details>

<p align="center"><a href="#top">↑ Về đầu trang</a>　·　<a href="https://github.com/BinhDang23/SmoothPet/issues">Báo lỗi</a></p>

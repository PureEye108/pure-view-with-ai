<p align="center"><img src="docs/img/icon.png" width="130" alt=""></p>
<h1 align="center">Pure View with Ai</h1>
<p align="center">Phần mềm xem ảnh miễn phí: nhận tên chim, hiện ảnh trên bản đồ và làm phim. Ngay trên máy của bạn, có AI hoặc không.<br><a href="https://github.com/PureEye108/pure-view-with-ai/releases/latest"><b>Tải về cho Windows</b></a> · <a href="https://pureeye108.github.io/pure-view-with-ai/vi.html">Trang web</a> · <a href="README.md">English</a></p>

![Ảnh một con sả đầu nâu với tên của nó](docs/img/vi-browse.jpg)

## Làm được gì

- **Tự nhận tên chim**: 11.172 loài. Chương trình nói rõ *chắc chắn*, *có lẽ*, *chỉ biết nhóm* hoặc *tôi không biết*, và dựa vào cả quốc gia, tháng chụp.
- Nút **Tên chim** ở menu chính (N): các tên hợp nhất, bấm một cái là sửa.
- **Xem lại tên chim** (Q): lần lượt các ảnh chưa chắc, có ảnh mẫu của chim Việt Nam.
- **Chia thư mục theo loài**, **danh sách chim** có ngày và nơi chụp, tìm theo tên chim.
- **Tin tức** theo ngôn ngữ của chương trình: chim ở Việt Nam, chim trên thế giới và tin quốc tế.
- **Trợ lý AI**, mở và đóng bằng nút ở mép phải (F8): cách dùng chương trình, hỏi về chim, thời tiết, hoặc bất cứ điều gì. Nó biết lịch của 764 loài chim Việt Nam và tin tức từ [Chim Về](https://chim-ve.pureeye.workers.dev/), kèm đường dẫn. Chương trình cho xem các mô hình AI và nói rõ mô hình nào chạy nhanh, chậm hay quá lớn so với máy của bạn; luôn chừa chỗ để mở ảnh RAW. Một cú bấm là AI miễn phí ([Ollama](https://ollama.com) và mô hình) nằm trong thư mục của chương trình, không cài gì vào Windows. Cũng dùng được khóa riêng của Gemini, ChatGPT hoặc Claude.
- **Bản đồ ảnh** (M) nằm trong chương trình, không cần internet: ảnh có GPS hoặc có thành phố. Hoàng Sa và Trường Sa luôn có trên bản đồ.
- **Thư mục thành phố**: kéo ảnh vào một thành phố. Không có gì bị sao chép; địa điểm ghi vào một tệp nhỏ `.xmp` cạnh ảnh. Các ảnh giống, chụp cùng lúc cũng được gắn, một cú bấm là hoàn lại.
- **Thành phố nào?** (P) Gợi ý từ tên thư mục và ảnh chụp gần giờ đó. AI trên máy bạn cũng có thể xem ảnh; chỉ lưu khi bạn bấm chọn.
- **Phim**: có sẵn [Memory Film Studio](https://github.com/PureEye108/memory-film-studio) với mười kiểu phim, nhạc miễn phí và bản đồ hành trình.
- Đủ chức năng xem ảnh: chấm sao, kiểm tra nét, so sánh, ảnh RAW của mọi hãng máy ảnh (đã thử 220 tệp mẫu từ khoảng 190 máy), chỉnh sửa, đổi định dạng, nhập ảnh từ máy ảnh. Làm từ [Pure Photo Viewer](https://github.com/PureEye108/pure-photo-viewer).
- Tên tiếng Việt có dấu sao (*) là do máy tự dịch, có thể sai; tên tiếng Anh luôn đứng bên cạnh.

![Ảnh trên bản đồ](docs/img/vi-map.webp)

## Có AI, hoặc đơn giản không cần mạng

Có hai bản tải. Bản lớn có đủ mọi thứ. Bản *simple* không có AI, không có tên chim và không bao giờ vào internet; xem ảnh, bản đồ, thư mục thành phố và làm phim thì như nhau. Ở bản lớn, bạn chọn khi mở lần đầu và đổi lại được trong cài đặt.

## Cài đặt

Windows 10 hoặc 11, 64 bit, bộ nhớ 8 GB. Giải nén tệp zip rồi mở *Pure View with Ai*. Chương trình chưa có chữ ký số nên Windows có thể hiện cảnh báo màu xanh: bấm *More info*, rồi *Run anyway*. Chưa có bản cho Mac và Linux.

## Chính xác đến đâu?

Với 521 ảnh công khai chụp ở Việt Nam, cỡ nhẹ cho tên đầu tiên đúng ở 88 trên 100 con. Trong các tên ghi *chắc chắn*, 7 trên 361 bị sai. Chim nhỏ, chim ở xa khó hơn nhiều. Với loài hiếm, hãy kiểm tra lại.

## Riêng tư

Việc nhận tên diễn ra trên máy của bạn. Chỉ khi bạn đồng ý, chương trình mới gửi ảnh nhỏ cắt riêng con chim, tên sai, tên đúng, quốc gia và tháng khi bạn sửa tên. Không bao giờ gửi cả tấm ảnh, tên tệp hay GPS. [Gửi gì và không gửi gì](https://birdnames.pureeye.art/privacy#vi).

## Giấy phép

Mã nguồn: MIT. Các mô hình có giấy phép riêng; vì BirdTrace là CC BY-NC 4.0 nên **không được dùng chương trình để kiếm tiền**.

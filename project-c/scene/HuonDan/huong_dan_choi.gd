extends Control
class_name HuongDanChoi

const SCENE_MENU_CHINH := "res://scene/menu/MenuChinh.tscn"

@onready var nut_quay_lai: Button = $KhungNoiDung/VBox/ThanhTieuDe/NutQuayLai
@onready var khung_bo_goc: PanelContainer = $KhungNoiDung/VBox/KhungBoGoc
@onready var noi_dung_hd: RichTextLabel = $KhungNoiDung/VBox/KhungBoGoc/LeTrong/NoiDungHuongDan

@onready var btn_tong_quan: Button = $KhungNoiDung/VBox/ThanhChonMuc/BtnTongQuan
@onready var btn_tim_not: Button = $KhungNoiDung/VBox/ThanhChonMuc/BtnTimNot
@onready var btn_nghe_not: Button = $KhungNoiDung/VBox/ThanhChonMuc/BtnNgheNot
@onready var btn_choi_sheet: Button = $KhungNoiDung/VBox/ThanhChonMuc/BtnChoiSheet

func _ready() -> void:
	_tao_style_giao_dien()
	btn_tong_quan.pressed.connect(func(): _hien_thi_muc(0))
	btn_tim_not.pressed.connect(func(): _hien_thi_muc(1))
	btn_nghe_not.pressed.connect(func(): _hien_thi_muc(2))
	btn_choi_sheet.pressed.connect(func(): _hien_thi_muc(3))
	nut_quay_lai.pressed.connect(_on_quay_lai)
	_hien_thi_muc(0)

func _tao_style_giao_dien() -> void:
	var style_khung := StyleBoxFlat.new()
	style_khung.bg_color = Color("#234666")
	style_khung.set_corner_radius_all(14)
	style_khung.shadow_color = Color(0, 0, 0, 0.25)
	style_khung.shadow_size = 6
	khung_bo_goc.add_theme_stylebox_override("panel", style_khung)

	for nut in [nut_quay_lai, btn_tong_quan, btn_tim_not, btn_nghe_not, btn_choi_sheet]:
		var style_nut := StyleBoxFlat.new()
		style_nut.bg_color = Color("#246FA8")
		style_nut.set_corner_radius_all(10)
		style_nut.border_width_bottom = 2
		style_nut.border_color = Color("#6FA9D1")
		nut.add_theme_stylebox_override("normal", style_nut)

		var style_hover := StyleBoxFlat.new()
		style_hover.bg_color = Color("#348BC7")
		style_hover.set_corner_radius_all(10)
		nut.add_theme_stylebox_override("hover", style_hover)

	noi_dung_hd.add_theme_color_override("default_color", Color("#F5F7FA"))
	noi_dung_hd.add_theme_font_size_override("normal_font_size", 20)
	noi_dung_hd.add_theme_font_size_override("bold_font_size", 22)

func _hien_thi_muc(chi_so: int) -> void:
	match chi_so:
		0:
			noi_dung_hd.text = _bbcode_tong_quan()
		1:
			noi_dung_hd.text = _bbcode_tim_not()
		2:
			noi_dung_hd.text = _bbcode_nghe_not()
		3:
			noi_dung_hd.text = _bbcode_choi_sheet()
		_:
			push_error("Mục hướng dẫn không hợp lệ: %d" % chi_so)
			return
	noi_dung_hd.scroll_to_line(0)

func _bbcode_tong_quan() -> String:
	return """[font_size=28][b][color=#FFD166]1. LÀM QUEN BÀN PHÍM & KẾT NỐI MIDI[/color][/b][/font_size]

Ứng dụng hỗ trợ luyện tập piano bằng đàn MIDI hoặc bàn phím ảo ở cạnh dưới màn hình. Bạn có thể dùng chuột để bấm phím ảo; nếu có đàn MIDI, hãy kết nối trước khi bắt đầu.

[b][color=#72EFDD]Trạng thái và cách đọc bàn phím[/color][/b]
• Nút MIDI ở góc dưới bên phải cho biết khu vực kết nối đàn.
• Các phím được ghi tên nốt và quãng tám; C là Đô, D là Rê, E là Mi, F là Fa, G là Sol, A là La, B là Si.
• C4 (Đô giữa) là mốc dễ nhận biết để định vị các nốt quanh bàn phím.
• Có thể bấm trực tiếp trên đàn ảo để làm quen trước khi sử dụng đàn thật.

[b][color=#72EFDD]Bắt đầu luyện tập[/color][/b]
Chọn một bài trong danh sách bài học, rồi làm theo hướng dẫn hiển thị trong từng chế độ. Điểm số và gợi ý trên màn hình giúp bạn theo dõi tiến độ; hãy thử chậm và chính xác trước khi tăng tốc."""

func _bbcode_tim_not() -> String:
	return """[font_size=28][b][color=#FFD166]2. CHẾ ĐỘ TÌM NỐT[/color][/b][/font_size]

Ở chế độ này, tên nốt và quãng tám xuất hiện trên màn hình. Nhiệm vụ của bạn là tìm đúng phím trên đàn ảo hoặc đàn MIDI. Ví dụ, C4 là phím Đô ở quãng tám 4.

[center][img=900]res://asset/huong_dan/tim_not.png[/img][/center]

[b][color=#72EFDD]Cách luyện tập[/color][/b]
• Đọc các nốt hiển thị ở giữa màn hình theo thứ tự từ trái sang phải.
• Dùng gợi ý ở dưới chuỗi nốt để xác định phím, chẳng hạn vị trí phím trắng bên cạnh nhóm hai hoặc ba phím đen.
• Nếu phím cần tìm được tô màu trên bàn phím, hãy dùng màu đó làm dấu hiệu định vị.
• Bấm từng nốt theo thứ tự; kiểm tra phản hồi và điểm số sau mỗi lần bấm."""

func _bbcode_nghe_not() -> String:
	return """[font_size=28][b][color=#FFD166]3. CHẾ ĐỘ NGHE VÀ ĐOÁN NỐT[/color][/b][/font_size]

Chế độ này rèn khả năng nhận biết cao độ bằng tai. Thay vì xem tên nốt trước, hãy nghe câu nhạc mẫu, đọc gợi ý rồi chọn các phím phù hợp.

[center][img=900]res://asset/huong_dan/nghe_not.png[/img][/center]

[b][color=#72EFDD]Cách luyện tập[/color][/b]
• Nghe câu nhạc mẫu khi bài bắt đầu; các dấu hỏi trên màn hình là những nốt cần đoán.
• Dựa vào gợi ý về hướng đi và nốt bắt đầu để suy luận cao độ. Ví dụ: hai nốt liền kề đi lên từ Đô giữa (C4).
• Nhấn [b]Nghe lại[/b] nếu cần nghe mẫu thêm lần nữa.
• Bấm các nốt đã đoán trên bàn phím và theo dõi kết quả để rút kinh nghiệm."""

func _bbcode_choi_sheet() -> String:
	return """[font_size=28][b][color=#FFD166]4. TẬP LUYỆN & CHƠI SHEET NHẠC[/color][/b][/font_size]

Sheet nhạc cuộn ngang để bạn theo dõi các nốt trước khi chúng tới vạch nhịp. Khuông phía trên dành cho tay phải (khóa Sol), khuông phía dưới dành cho tay trái (khóa Fa).

[center][img=900]res://asset/huong_dan/choi_sheet_2.png[/img][/center]

[b][color=#72EFDD]Đọc sheet và luyện tập[/color][/b]
• Tên nốt trên thanh màu giúp bạn nhận ra cao độ; màu sắc hỗ trợ phân biệt các nốt.
• Độ dài thanh nốt thể hiện thời gian cần giữ phím. Hãy chú ý các nốt kéo dài và phối hợp hai tay.
• Bắt đầu với tốc độ vừa phải, nhìn vị trí nốt trên khuông rồi bấm phím tương ứng.

[center][img=900]res://asset/huong_dan/choi_sheet_1.png[/img][/center]

[b][color=#72EFDD]Thanh công cụ[/color][/b]
• Nhấn nút ≡ ở góc trên bên trái để mở thanh công cụ.
• [b]Chờ bấm phím:[/b] tạm dừng tại nốt cần chơi cho đến khi bạn bấm đúng.
• [b]Âm thanh nhịp:[/b] bật tiếng nhịp đều để giữ tốc độ.
• [b]Tên gợi ý và Tô phím:[/b] bật/tắt tên nốt hoặc màu chỉ dẫn trên bàn phím.
• [b]Nhạc và Vocal:[/b] bật/tắt nhạc đệm và giọng hát mẫu nếu bài có hỗ trợ."""

func _on_quay_lai() -> void:
	var ket_qua := get_tree().change_scene_to_file(SCENE_MENU_CHINH)
	if ket_qua != OK:
		push_error("Không thể mở menu chính: %s" % error_string(ket_qua))

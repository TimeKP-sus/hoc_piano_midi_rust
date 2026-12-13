extends HocVideo

@onready var video: VideoStreamPlayer = $video
@onready var panel: Control = $panel
@onready var thanh_tua: HSlider = $panel/thanh_tua
@onready var thoi_gian: Label = $panel/thanh_tua/thoi_gian
@onready var ten_bai_hoc: Label = $panel/ten_bai_hoc
@onready var nguoi_tao: Label = $panel/nguoi_tao
@onready var hoan_thanh: Button = $hoan_thanh

var cac_chu_thich:Array[Dictionary]

var dang_keo_thanh: bool = false
var video_dang_chay: bool = true
var dang_phat_truoc_khi_tua: bool = true
var dang_phat_truoc_khi_mo_menu: bool = false
var menu_dang_mo: bool = false
var da_xem_xong_luot_nay: bool = false
var thoi_gian_xem_lon_nhat: float = 0.0
var tong_thoi_gian_video: float = 0.0
var da_luu_tien_do: bool = false

# Biến đếm thời gian chuột đứng yên
var thoi_gian_chuot_bat_dong: float = 0.0

var label_tween: Tween
var panel_tween: Tween

func sang_duong_dan_thuc(duong_dan: String) -> String:
	var path := duong_dan.strip_edges()
	if path.begins_with("res://") and not OS.has_feature("editor"):
		return OS.get_executable_path().get_base_dir().path_join(path.trim_prefix("res://"))
	return ProjectSettings.globalize_path(path)

func _ready() -> void:
	hoan_thanh.visible = false
	hoan_thanh.disabled = false
	da_xem_xong_luot_nay = false
	thoi_gian_xem_lon_nhat = 0.0
	tong_thoi_gian_video = 0.0
	da_luu_tien_do = false
	if not hoan_thanh.pressed.is_connected(_quay_ve_ds):
		hoan_thanh.pressed.connect(_quay_ve_ds)

	var nut_quay_lai := get_node_or_null("NutMenu/Menu/quay_lai") as BaseButton
	if nut_quay_lai and not nut_quay_lai.button_down.is_connected(_luu_tien_do_truoc_khi_thoat):
		nut_quay_lai.button_down.connect(_luu_tien_do_truoc_khi_thoat)

	print("[HocVideo] duong_dan_bai_hoc = '", self.duong_dan_bai_hoc, "'")
	self.khoi_dong_bai_hoc()

	ten_bai_hoc.text = self.get_ten_bai_hoc()
	nguoi_tao.text = self.get_nguoi_tao()
	cac_chu_thich = self.get_cac_moc_thoi_gian()

	var duong_dan_res: String = self.duong_dan_video.strip_edges()
	print("[HocVideo] Sau doc JSON -> duong_dan_video = '", duong_dan_res, "'")
	if not duong_dan_res.is_empty():
		var duong_dan_thuc: String = sang_duong_dan_thuc(duong_dan_res)
		print("[HocVideo] Duong dan thuc = '", duong_dan_thuc, "' | Exists = ", FileAccess.file_exists(duong_dan_thuc))

		if not FileAccess.file_exists(duong_dan_thuc):
			push_error("Không tìm thấy tệp video tại: " + duong_dan_thuc)
			return

		var luong_moi = NativeVideoStream.new()
		luong_moi.file = duong_dan_thuc

		video.stream = luong_moi
		video.play()
		video.paused = false
		video_dang_chay = true
		
		thanh_tua.max_value = video.get_stream_length()
		
		hieu_ung_xuat_hien()
		hien_thi_panel()

func hieu_ung_xuat_hien():
	if label_tween: label_tween.kill()
	
	ten_bai_hoc.modulate.a = 0.0
	nguoi_tao.modulate.a = 0.0
	
	label_tween = create_tween()
	label_tween.tween_property(ten_bai_hoc, "modulate:a", 1.0, 0.5)
	label_tween.parallel().tween_property(nguoi_tao, "modulate:a", 1.0, 0.5)
	label_tween.tween_interval(4.0)
	label_tween.tween_property(ten_bai_hoc, "modulate:a", 0.0, 1.0)
	label_tween.parallel().tween_property(nguoi_tao, "modulate:a", 0.0, 1.0)

# ================= HỆ THỐNG PANEL THÔNG MINH =================

# BẮT SỰ KIỆN: Chuột có nhúc nhích là hiện Panel, reset đồng hồ về 0
func _input(event: InputEvent) -> void:
	if event is InputEventMouseMotion:
		thoi_gian_chuot_bat_dong = 0.0
		hien_thi_panel()

func hien_thi_panel():
	Input.set_mouse_mode(Input.MOUSE_MODE_VISIBLE)
	# Chỉ tạo hiệu ứng nếu panel đang bị mờ đi
	if panel.modulate.a < 1.0 and (panel_tween == null or not panel_tween.is_running()):
		if panel_tween: panel_tween.kill()
		panel_tween = create_tween()
		panel_tween.tween_property(panel, "modulate:a", 1.0, 0.2)

func an_panel():
	Input.set_mouse_mode(Input.MOUSE_MODE_HIDDEN)
	# Chỉ ẩn nếu nó đang hiện rõ
	if panel.modulate.a > 0.0 and (panel_tween == null or not panel_tween.is_running()):
		if panel_tween: panel_tween.kill()
		panel_tween = create_tween()
		panel_tween.tween_property(panel, "modulate:a", 0.0, 0.5)

# ================= XỬ LÝ VIDEO & THỜI GIAN =================

func _process(delta: float) -> void:
	if video.stream == null:
		printerr("khong thay video")
		ten_bai_hoc.text = tr("HOCVIDEO_NOT_FOUND")
		set_process(false)
		return

	var tong_thoi_gian: float = video.get_stream_length()
	if tong_thoi_gian > 0:
		tong_thoi_gian_video = tong_thoi_gian
		if thanh_tua.max_value != tong_thoi_gian:
			thanh_tua.max_value = tong_thoi_gian
		
	var thoi_gian_hien_thi: float = 0.0
	
	if dang_keo_thanh:
		thoi_gian_hien_thi = thanh_tua.value
	else:
		if video.is_playing() and not video.paused:
			thanh_tua.value = video.stream_position
		thoi_gian_hien_thi = video.stream_position

	if thoi_gian_hien_thi > thoi_gian_xem_lon_nhat:
		thoi_gian_xem_lon_nhat = thoi_gian_hien_thi

	thoi_gian.text = dinh_dang_thoi_gian(thoi_gian_hien_thi) + " / " + dinh_dang_thoi_gian(tong_thoi_gian)

	if not dang_keo_thanh and not da_xem_xong_luot_nay and not menu_dang_mo:
		thoi_gian_chuot_bat_dong += delta
		if thoi_gian_chuot_bat_dong > 1.5:
			an_panel()

# ================= KÉO THANH TUA =================

func _on_thanh_tua_drag_started() -> void:
	dang_keo_thanh = true
	# Lưu lại trạng thái trước khi tua và TẠM DỪNG video
	dang_phat_truoc_khi_tua = !video.paused
	video.paused = true
	video_dang_chay = false


func _on_thanh_tua_drag_ended(value_changed: bool) -> void:
	dang_keo_thanh = false
	
	if value_changed:
		video.stream_position = thanh_tua.value
		if thanh_tua.value < thanh_tua.max_value - 1.0:
			da_xem_xong_luot_nay = false
			hoan_thanh.visible = false
			hoan_thanh.scale = Vector2.ONE
			hoan_thanh.modulate.a = 1.0
			Input.set_mouse_mode(Input.MOUSE_MODE_VISIBLE)
		
	if dang_phat_truoc_khi_tua:
		video.paused = false
		video_dang_chay = true
	else:
		video_dang_chay = false
		if value_changed:
			video.paused = false
			await get_tree().process_frame
			await get_tree().process_frame
			video.paused = true  

# ================= NÚT TƯƠNG TÁC =================

func _on_video_gui_input(event: InputEvent) -> void:
	# Click trực tiếp lên màn hình video để Dừng/Phát (Chuẩn Youtube)
	if event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_LEFT:
		_on_dung_lai_button_down()

func _on_dung_lai_button_down() -> void:
	if video_dang_chay:
		video.paused = true
		video_dang_chay = false
	else:
		video.paused = false
		video_dang_chay = true

func dinh_dang_thoi_gian(giay: float) -> String:
	var phut:int = int(giay / 60.0)
	var giay_le:int = int(giay) % 60
	return "%02d:%02d" % [phut, giay_le]


func _on_menu_button_down() -> void:
	pass # Replace with function body.

func _luu_tien_do_truoc_khi_thoat() -> void:
	if da_luu_tien_do:
		return
	if tong_thoi_gian_video > 0.0 and thoi_gian_xem_lon_nhat > 0.0:
		da_luu_tien_do = true
		self.cap_nhat_tien_do_video(thoi_gian_xem_lon_nhat, tong_thoi_gian_video)

func _on_video_finished() -> void:
	if da_xem_xong_luot_nay:
		return
	da_xem_xong_luot_nay = true
	video_dang_chay = false
	if not da_luu_tien_do:
		da_luu_tien_do = true
		self.cap_nhat_tien_do_video(1.0, 1.0)
	hien_thi_panel()

	hoan_thanh.visible = true
	hoan_thanh.pivot_offset = hoan_thanh.size / 2.0
	hoan_thanh.scale = Vector2(0.8, 0.8)
	hoan_thanh.modulate.a = 0.0

	var tw := create_tween().set_parallel(true)
	tw.tween_property(hoan_thanh, "modulate:a", 1.0, 0.25)
	tw.tween_property(hoan_thanh, "scale", Vector2.ONE, 0.3).set_trans(Tween.TRANS_BACK).set_ease(Tween.EASE_OUT)

func _giai_phong_video() -> void:
	set_process(false)
	if label_tween:
		label_tween.kill()
	if panel_tween:
		panel_tween.kill()
	if is_instance_valid(video):
		video.stop()
		video.stream = null

func dat_tam_dung_tu_menu(tam_dung: bool) -> void:
	menu_dang_mo = tam_dung
	if not is_instance_valid(video):
		return
	if tam_dung:
		dang_phat_truoc_khi_mo_menu = video_dang_chay and not video.paused
		video.paused = true
		video_dang_chay = false
		hien_thi_panel()
	else:
		if dang_phat_truoc_khi_mo_menu and not da_xem_xong_luot_nay:
			video.paused = false
			video_dang_chay = true

func _exit_tree() -> void:
	_luu_tien_do_truoc_khi_thoat()
	Input.set_mouse_mode(Input.MOUSE_MODE_VISIBLE)
	_giai_phong_video()

func _quay_ve_ds() -> void:
	hoan_thanh.disabled = true
	Input.set_mouse_mode(Input.MOUSE_MODE_VISIBLE)
	_giai_phong_video()
	await get_tree().process_frame
	get_tree().change_scene_to_file("res://scene/menu/DanhSachBaiHoc.tscn")

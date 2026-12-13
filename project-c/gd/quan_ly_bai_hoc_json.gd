extends QuanLyBaiHocJson

@onready var tim_kiem_input: LineEdit = $KhungTrai/VBox/HangLoc/TimKiem_Input
@onready var loc_loai_opt: OptionButton = $KhungTrai/VBox/HangLoc/LocLoai_Opt
@onready var thong_ke_lbl: Label = $KhungTrai/VBox/ThongKe_Lbl
@onready var danh_sach_bai: ItemList = $KhungTrai/VBox/DanhSachBai

@onready var nhan_loai: Label = $KhungPhai/VBox/HangTieuDePhai/NhanLoai
@onready var duong_dan_lbl: Label = $KhungPhai/VBox/DuongDan_Lbl
@onready var form_container: VBoxContainer = $KhungPhai/VBox/ScrollForm/FormContainer
@onready var trang_thai_lbl: Label = $KhungPhai/VBox/TrangThai_Lbl

@onready var btn_tai_lai: Button = $ThanhTren/HBox/Btn_TaiLai
@onready var btn_luu: Button = $ThanhTren/HBox/Btn_Luu
@onready var btn_xoa: Button = $ThanhTren/HBox/Btn_Xoa
@onready var btn_ve_menu: Button = $ThanhTren/HBox/Btn_VeMenu
@onready var hop_thoai_xoa: ConfirmationDialog = $HopThoaiXoa

const BO_LOC_LOAI := [
	{"ma": "", "key": "QUANLYJSON_TYPE_ALL"},
	{"ma": "choi_sheet", "key": "QUANLYJSON_TYPE_SHEET"},
	{"ma": "luyen_tap_sheet", "key": "QUANLYJSON_TYPE_PRACTICE"},
	{"ma": "tim_not", "key": "QUANLYJSON_TYPE_FIND"},
	{"ma": "nghe_va_doan_not", "key": "QUANLYJSON_TYPE_LISTEN"},
	{"ma": "xem_video", "key": "QUANLYJSON_TYPE_VIDEO"},
	{"ma": "danh_sach", "key": "QUANLYJSON_TYPE_CHAPTERS"},
]

var tat_ca_file: Array = []
var ds_hien_thi: Array = []
var muc_dang_chon: Dictionary = {}
var cac_control: Dictionary = {}

func _ready() -> void:
	loc_loai_opt.clear()
	for i in range(BO_LOC_LOAI.size()):
		loc_loai_opt.add_item(tr(BO_LOC_LOAI[i]["key"]), i)

	tim_kiem_input.text_changed.connect(func(_t): _cap_nhat_danh_sach())
	loc_loai_opt.item_selected.connect(func(_i): _cap_nhat_danh_sach())
	danh_sach_bai.item_selected.connect(_khi_chon_bai)

	btn_tai_lai.pressed.connect(_tai_lai_danh_sach)
	btn_luu.pressed.connect(_khi_bam_luu)
	btn_xoa.pressed.connect(_khi_bam_xoa)
	btn_ve_menu.pressed.connect(func(): get_tree().change_scene_to_file("res://scene/menu/MenuChinh.tscn"))
	hop_thoai_xoa.confirmed.connect(_thuc_hien_xoa)

	btn_luu.disabled = true
	btn_xoa.disabled = true
	_tai_lai_danh_sach()

func _ten_loai_dich(ma: String) -> String:
	for loai in BO_LOC_LOAI:
		if loai["ma"] == ma:
			return tr(loai["key"])
	return tr("QUANLYJSON_TYPE_UNKNOWN")

# ================= QUÉT & LỌC DANH SÁCH (GỌI RUST) =================

func _tai_lai_danh_sach() -> void:
	tat_ca_file = self.quet_tat_ca_bai_hoc()
	_cap_nhat_danh_sach()
	_bao_trang_thai(tr("QUANLYJSON_SCAN_DONE") % tat_ca_file.size(), Color(0.7, 0.92, 1))

func _cap_nhat_danh_sach() -> void:
	var tu_khoa := tim_kiem_input.text.strip_edges().to_lower()
	var ma_loc: String = BO_LOC_LOAI[max(0, loc_loai_opt.selected)]["ma"]

	ds_hien_thi.clear()
	danh_sach_bai.clear()

	for item in tat_ca_file:
		if not ma_loc.is_empty() and item["loai"] != ma_loc:
			continue
		if not tu_khoa.is_empty() and not (tu_khoa in item["ten_hien_thi"].to_lower() or tu_khoa in item["ten_file"].to_lower()):
			continue
		ds_hien_thi.append(item)
		danh_sach_bai.add_item(tr("QUANLYJSON_FILE_ENTRY") % [_ten_loai_dich(item["loai"]), item["ten_hien_thi"], item["ten_file"]])

	thong_ke_lbl.text = tr("QUANLYJSON_FILE_COUNT") % [ds_hien_thi.size(), tat_ca_file.size()]

# ================= HIỂN THỊ FORM THEO LOẠI BÀI =================

func _khi_chon_bai(index: int) -> void:
	if index < 0 or index >= ds_hien_thi.size():
		return
	muc_dang_chon = ds_hien_thi[index]
	var data: Dictionary = self.doc_chi_tiet_json(muc_dang_chon["abs_path"], muc_dang_chon["loai"])
	if data.has("_loi"):
		_bao_trang_thai(str(data["_loi"]), Color(1, 0.45, 0.45))
		return

	nhan_loai.text = _ten_loai_dich(muc_dang_chon["loai"])
	duong_dan_lbl.text = tr("QUANLYJSON_FILE_PATH") % muc_dang_chon["abs_path"]
	btn_luu.disabled = false
	btn_xoa.disabled = false
	_dung_form(muc_dang_chon["loai"], data)
	_bao_trang_thai(tr("QUANLYJSON_LOADED"), Color(0.75, 0.95, 1))

func _xoa_form() -> void:
	cac_control.clear()
	for c in form_container.get_children():
		c.queue_free()

func _dung_form(loai: String, d: Dictionary) -> void:
	_xoa_form()
	match loai:
		"choi_sheet":
			_them_ghi_chu(tr("QUANLYJSON_SHEET_NOTE") % [d.get("so_not_k1", 0), d.get("so_not_k2", 0)])
			_them_line("ten_bai_hat", tr("QUANLYJSON_SONG_TITLE"), str(d.get("ten_bai_hat", "")))
			_them_line("tac_gia", tr("QUANLYJSON_AUTHOR"), str(d.get("tac_gia", "")))
			_them_line("nguoi_tao_sheet", tr("QUANLYJSON_SHEET_CREATOR"), str(d.get("nguoi_tao_sheet", "")))
			_them_opt("loai_vach_nhip", tr("QUANLYJSON_BAR_TYPE"), ["4/4", "3/4", "2/4", "6/8", "3/8"], str(d.get("loai_vach_nhip", "4/4")))
			_them_spin("bpm", tr("QUANLYJSON_BPM"), float(d.get("bpm", 120.0)), 20, 300, 1)
			_them_spin("mien_not_bat_dau_k1", tr("QUANLYJSON_START_RANGE_K1"), float(d.get("mien_not_bat_dau_k1", 36)), 0, 83, 1)
			_them_spin("mien_not_bat_dau_k2", tr("QUANLYJSON_START_RANGE_K2"), float(d.get("mien_not_bat_dau_k2", 24)), 0, 83, 1)
			_them_line("duong_dan_nhac", tr("QUANLYJSON_MUSIC_PATH"), str(d.get("duong_dan_nhac", "")))
			_them_line("duong_dan_loi", tr("QUANLYJSON_VOCAL_PATH"), str(d.get("duong_dan_loi", "")))
			_them_spin("do_tre_nhac_ms", tr("QUANLYJSON_MUSIC_DELAY"), float(d.get("do_tre_nhac_ms", 0)), -5000, 5000, 10)
			_them_spin("do_tre_loi_ms", tr("QUANLYJSON_VOCAL_DELAY"), float(d.get("do_tre_loi_ms", 0)), -5000, 5000, 10)

		"luyen_tap_sheet":
			_them_line("ten_bai_hoc", tr("QUANLYJSON_LESSON_TITLE"), str(d.get("ten_bai_hoc", "")))
			_them_line("duong_dan_sheet", tr("QUANLYJSON_SOURCE_SHEET"), str(d.get("duong_dan_sheet", "")))
			_them_opt("khuong", tr("QUANLYJSON_PRACTICE_STAFF"), ["1", "2", "12"], str(d.get("khuong", "12")), [tr("QUANLYJSON_RIGHT_HAND"), tr("QUANLYJSON_LEFT_HAND"), tr("QUANLYJSON_BOTH_HANDS")])
			_them_line("phan_thoi_gian", tr("QUANLYJSON_BEAT_RANGE"), str(d.get("phan_thoi_gian", "0-16")))
			_them_spin("bpm_tuy_chinh", tr("QUANLYJSON_CUSTOM_BPM"), float(d.get("bpm_tuy_chinh", 90)), 0, 300, 1)
			_them_spin("do_tre_nhac_ms", tr("QUANLYJSON_MUSIC_DELAY"), float(d.get("do_tre_nhac_ms", 0)), -5000, 5000, 10)
			_them_check("cho_phep_cho", tr("QUANLYJSON_WAIT_FOR_KEY"), bool(d.get("cho_phep_cho", true)))
			_them_check("cho_phep_am_thanh_nhip", tr("QUANLYJSON_METRONOME"), bool(d.get("cho_phep_am_thanh_nhip", true)))
			_them_check("hien_thi_ten_khac", tr("QUANLYJSON_SHOW_NOTE_HINT"), bool(d.get("hien_thi_ten_khac", true)))
			_them_check("to_mau_phim", tr("QUANLYJSON_HIGHLIGHT_KEYS"), bool(d.get("to_mau_phim", true)))
			_them_check("phat_nhac", tr("QUANLYJSON_PLAY_MUSIC"), bool(d.get("phat_nhac", false)))
			_them_check("phat_loi", tr("QUANLYJSON_PLAY_VOCAL"), bool(d.get("phat_loi", false)))
			_them_area("cac_ghi_chu_txt", tr("QUANLYJSON_BEAT_NOTES"), str(d.get("cac_ghi_chu_txt", "")), 170)

		"tim_not", "nghe_va_doan_not":
			_them_line("ten_bai_hoc", tr("QUANLYJSON_LESSON_TITLE"), str(d.get("ten_bai_hoc", "")))
			_them_line("nguoi_tao", tr("QUANLYJSON_CREATOR"), str(d.get("nguoi_tao", "")))
			_them_area("cau_hoi_txt", tr("QUANLYJSON_QUESTION_LIST"), str(d.get("cau_hoi_txt", "")), 320)

		"xem_video":
			_them_line("ten_bai_hoc", tr("QUANLYJSON_LESSON_TITLE"), str(d.get("ten_bai_hoc", "")))
			_them_line("nguoi_tao", tr("QUANLYJSON_CREATOR"), str(d.get("nguoi_tao", "")))
			_them_line("duong_dan_video", tr("QUANLYJSON_VIDEO_PATH"), str(d.get("duong_dan_video", "")))
			_them_area("moc_video_txt", tr("QUANLYJSON_VIDEO_MARKERS"), str(d.get("moc_video_txt", "")), 260)

		"danh_sach":
			_them_line("ten_chuong", tr("QUANLYJSON_CHAPTER_NAME"), str(d.get("ten_chuong", "")))
			_them_area("ds_chuong_txt", tr("QUANLYJSON_CHAPTER_LESSONS"), str(d.get("ds_chuong_txt", "")), 320)

# ================= LƯU & XÓA (GỌI RUST) =================

func _khi_bam_luu() -> void:
	if muc_dang_chon.is_empty():
		return
	var form_data := {}
	for key in cac_control:
		var ctrl = cac_control[key]
		if ctrl is LineEdit or ctrl is TextEdit:
			form_data[key] = ctrl.text
		elif ctrl is SpinBox:
			form_data[key] = ctrl.value
		elif ctrl is CheckButton:
			form_data[key] = ctrl.button_pressed
		elif ctrl is OptionButton:
			form_data[key] = str(ctrl.get_item_metadata(ctrl.selected))

	if self.luu_chi_tiet_json(muc_dang_chon["abs_path"], muc_dang_chon["loai"], form_data):
		var path_cu: String = muc_dang_chon["abs_path"]
		_tai_lai_danh_sach()
		for i in range(ds_hien_thi.size()):
			if ds_hien_thi[i]["abs_path"] == path_cu:
				danh_sach_bai.select(i)
				muc_dang_chon = ds_hien_thi[i]
				break
		_bao_trang_thai(tr("QUANLYJSON_SAVE_SUCCESS"), Color(0.45, 1, 0.65))
	else:
		_bao_trang_thai(tr("QUANLYJSON_SAVE_ERROR"), Color(1, 0.45, 0.45))

func _khi_bam_xoa() -> void:
	if muc_dang_chon.is_empty():
		return
	hop_thoai_xoa.dialog_text = tr("QUANLYJSON_DELETE_CONFIRM_MESSAGE").replace("\\n", "\n") % [muc_dang_chon["ten_hien_thi"], muc_dang_chon["ten_file"]]
	hop_thoai_xoa.popup_centered()

func _thuc_hien_xoa() -> void:
	if muc_dang_chon.is_empty():
		return
	var ten_file: String = muc_dang_chon["ten_file"]
	if self.xoa_file_json(muc_dang_chon["abs_path"]):
		muc_dang_chon = {}
		_xoa_form()
		nhan_loai.text = ""
		duong_dan_lbl.text = tr("QUANLYJSON_DETAILS_HINT")
		btn_luu.disabled = true
		btn_xoa.disabled = true
		_tai_lai_danh_sach()
		_bao_trang_thai(tr("QUANLYJSON_FILE_DELETED") % ten_file, Color(1, 0.78, 0.45))
	else:
		_bao_trang_thai(tr("QUANLYJSON_DELETE_ERROR"), Color(1, 0.45, 0.45))

# ================= HELPER DỰNG UI =================

func _bao_trang_thai(noi_dung: String, mau: Color) -> void:
	trang_thai_lbl.text = noi_dung
	trang_thai_lbl.add_theme_color_override("font_color", mau)

func _them_ghi_chu(text: String) -> void:
	var lbl := Label.new()
	lbl.text = text
	lbl.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	lbl.add_theme_color_override("font_color", Color(0.65, 0.95, 0.78))
	lbl.add_theme_font_size_override("font_size", 15)
	form_container.add_child(lbl)

func _them_dong(nhan: String, ctrl: Control) -> void:
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 12)
	var lbl := Label.new()
	lbl.text = nhan
	lbl.custom_minimum_size = Vector2(210, 0)
	lbl.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	lbl.add_theme_color_override("font_color", Color(0.88, 0.95, 1, 1))
	lbl.add_theme_font_size_override("font_size", 16)
	row.add_child(lbl)
	row.add_child(ctrl)
	form_container.add_child(row)

func _them_line(key: String, nhan: String, val: String) -> void:
	var inp := LineEdit.new()
	inp.text = val
	inp.custom_minimum_size = Vector2(0, 42)
	inp.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	inp.add_theme_font_size_override("font_size", 16)
	_them_dong(nhan, inp)
	cac_control[key] = inp

func _them_spin(key: String, nhan: String, val: float, min_v: float, max_v: float, step_v: float) -> void:
	var sp := SpinBox.new()
	sp.min_value = min_v
	sp.max_value = max_v
	sp.step = step_v
	sp.value = val
	sp.custom_minimum_size = Vector2(180, 42)
	var sp_edit := sp.get_line_edit()
	if sp_edit != null:
		sp_edit.add_theme_font_size_override("font_size", 16)
	_them_dong(nhan, sp)
	cac_control[key] = sp

func _them_check(key: String, nhan: String, val: bool) -> void:
	var cb := CheckButton.new()
	cb.text = nhan
	cb.button_pressed = val
	cb.custom_minimum_size = Vector2(0, 40)
	cb.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	cb.add_theme_font_size_override("font_size", 16)
	form_container.add_child(cb)
	cac_control[key] = cb

func _them_opt(key: String, nhan: String, gia_tri_list: Array, hien_tai: String, nhan_list: Array = []) -> void:
	var opt := OptionButton.new()
	opt.custom_minimum_size = Vector2(240, 42)
	opt.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	opt.add_theme_font_size_override("font_size", 16)
	var idx_chon := 0
	for i in range(gia_tri_list.size()):
		var lbl_item: String = nhan_list[i] if i < nhan_list.size() else str(gia_tri_list[i])
		opt.add_item(lbl_item, i)
		opt.set_item_metadata(i, str(gia_tri_list[i]))
		if str(gia_tri_list[i]) == hien_tai:
			idx_chon = i
	opt.select(idx_chon)
	_them_dong(nhan, opt)
	cac_control[key] = opt

func _them_area(key: String, nhan: String, val: String, cao: int) -> void:
	var lbl := Label.new()
	lbl.text = nhan
	lbl.add_theme_font_size_override("font_size", 16)
	lbl.add_theme_color_override("font_color", Color(0.88, 0.95, 1))
	form_container.add_child(lbl)
	var te := TextEdit.new()
	te.text = val
	te.custom_minimum_size = Vector2(0, cao)
	te.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	te.add_theme_font_size_override("font_size", 15)
	form_container.add_child(te)
	cac_control[key] = te

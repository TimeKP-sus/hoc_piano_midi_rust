extends Node

@onready var btn_lay_ds_chuong: Button = get_parent().get_node("PanelChonChuong/VBox/HangChonChuong/PanelTaiVe/VBox/Btn_LayDanhSach")
@onready var btn_lay_ds_local: Button = get_parent().get_node("PanelChonChuong/VBox/HangChonChuong/PanelTaiLen/VBox/Btn_LayDanhSachLocal")
@onready var ds_chuong_drive_list: ItemList = get_parent().get_node("PanelChonChuong/VBox/HangChonChuong/PanelTaiVe/VBox/DanhSachChuongDrive")
@onready var ds_chuong_local_list: ItemList = get_parent().get_node("PanelChonChuong/VBox/HangChonChuong/PanelTaiLen/VBox/DanhSachChuongLocal")
@onready var btn_tai_ve: Button = get_parent().get_node("PanelChonChuong/VBox/HangChonChuong/PanelTaiVe/VBox/Btn_TaiVe")
@onready var btn_tai_len: Button = get_parent().get_node("PanelChonChuong/VBox/HangChonChuong/PanelTaiLen/VBox/Btn_TaiLen")
@onready var btn_kiem_tra_mang: Button = get_parent().get_node("KhungDrive/VBox/HangDrive/Btn_KiemTraMang")
@onready var trang_thai_mang: Label = get_parent().get_node("KhungDrive/VBox/HangDrive/TrangThaiMang")
@onready var btn_mo_panel: Button = get_parent().get_node("KhungDrive/VBox/HangDrive/Btn_MoPanel")
@onready var btn_dong_panel: Button = get_parent().get_node("PanelChonChuong/VBox/HangTieuDe/Btn_DongPanel")
@onready var panel_chon_chuong: Panel = get_parent().get_node("PanelChonChuong")
@onready var tien_trinh: ProgressBar = get_parent().get_node("PanelChonChuong/VBox/TienTrinh")
@onready var trang_thai: Label = get_parent().get_node("PanelChonChuong/VBox/TrangThai")

var gg_driver: GgDriver
var _co_loi_trong_qua_trinh := false
var _thong_tin_loi := ""
var _dang_tac_vu := false
var ds_chuong_drive: Array[Dictionary] = []
var ds_chuong_local: Array[Dictionary] = []

func _ready() -> void:
	gg_driver = GgDriver.new()
	add_child(gg_driver)
	gg_driver.tien_trinh_thay_doi.connect(_cap_nhat_tien_trinh)
	gg_driver.dong_bo_hoan_tat.connect(_khi_dong_bo_hoan_tat)
	gg_driver.co_loi.connect(_khi_co_loi)
	gg_driver.ket_noi_kiem_tra_xong.connect(_khi_kiem_tra_mang_xong)
	gg_driver.danh_sach_chuong_drive_xong.connect(_khi_lay_ds_chuong_xong)

	btn_lay_ds_chuong.pressed.connect(_lay_ds_chuong)
	btn_lay_ds_local.pressed.connect(_lay_ds_chuong_local)
	btn_tai_ve.pressed.connect(_tai_ve_chuong_dang_chon)
	btn_tai_len.pressed.connect(_tai_len_chuong_dang_chon)
	btn_kiem_tra_mang.pressed.connect(_kiem_tra_mang)
	btn_mo_panel.pressed.connect(func(): panel_chon_chuong.visible = true)
	btn_dong_panel.pressed.connect(func(): panel_chon_chuong.visible = false)
	ds_chuong_drive_list.item_selected.connect(_khi_chon_chuong_drive)
	ds_chuong_local_list.item_selected.connect(_khi_chon_chuong_local)
	_lay_ds_chuong_local()
	_cap_nhat_nut_tac_vu()

func _lay_ds_chuong() -> void:
	_dang_tac_vu = true
	_cap_nhat_nut_tac_vu()
	trang_thai.text = "Đang lấy danh sách JSON chương từ Drive..."
	gg_driver.lay_danh_sach_chuong_drive()

func _khi_lay_ds_chuong_xong(thanh_cong: bool, danh_sach: Array, thong_bao: String) -> void:
	_dang_tac_vu = false
	ds_chuong_drive.clear()
	ds_chuong_drive_list.clear()
	if thanh_cong:
		for item in danh_sach:
			ds_chuong_drive.append(item)
			ds_chuong_drive_list.add_item(str(item["ten_file"]))
	_cap_nhat_nut_tac_vu()
	trang_thai.text = thong_bao
	trang_thai.add_theme_color_override(
		"font_color",
		Color(0.55, 1, 0.72, 1) if thanh_cong else Color(1, 0.48, 0.48, 1)
	)

func _lay_ds_chuong_local() -> void:
	ds_chuong_local = gg_driver.lay_danh_sach_chuong_local()
	ds_chuong_local_list.clear()
	for item in ds_chuong_local:
		ds_chuong_local_list.add_item(str(item["ten_file"]))
	_cap_nhat_nut_tac_vu()
	trang_thai.text = "Đã tìm thấy %d JSON chương cục bộ." % ds_chuong_local.size()

func _tai_ve_chuong_dang_chon() -> void:
	var muc_chon := ds_chuong_drive_list.get_selected_items()
	if muc_chon.is_empty():
		return
	var duong_dan_chuong: String = str(ds_chuong_drive[muc_chon[0]]["duong_dan"])
	_bat_dau_dong_bo("Đang tải chương và các file được JSON tham chiếu...")
	gg_driver.tai_ve_chuong(duong_dan_chuong)

func _tai_len_chuong_dang_chon() -> void:
	var muc_chon := ds_chuong_local_list.get_selected_items()
	if muc_chon.is_empty():
		return
	var ds_chuong: Array[String] = [str(ds_chuong_local[muc_chon[0]]["duong_dan"])]
	_bat_dau_dong_bo("Đang tải chương và các file được JSON tham chiếu lên Drive...")
	gg_driver.tai_len_drive("", ds_chuong)

func _khi_chon_chuong_drive(_vi_tri: int) -> void:
	_cap_nhat_nut_tac_vu()

func _khi_chon_chuong_local(_vi_tri: int) -> void:
	_cap_nhat_nut_tac_vu()

func _cap_nhat_nut_tac_vu() -> void:
	btn_lay_ds_chuong.disabled = _dang_tac_vu
	btn_lay_ds_local.disabled = _dang_tac_vu
	btn_tai_ve.disabled = _dang_tac_vu or ds_chuong_drive_list.get_selected_items().is_empty()
	btn_tai_len.disabled = _dang_tac_vu or ds_chuong_local_list.get_selected_items().is_empty()
	btn_dong_panel.disabled = _dang_tac_vu

func _kiem_tra_mang() -> void:
	btn_kiem_tra_mang.disabled = true
	trang_thai_mang.text = "Đang kiểm tra..."
	trang_thai_mang.add_theme_color_override("font_color", Color(1, 0.85, 0.42, 1))
	gg_driver.kiem_tra_mang()

func _khi_kiem_tra_mang_xong(online: bool, thong_bao: String) -> void:
	btn_kiem_tra_mang.disabled = false
	trang_thai_mang.text = "Online" if online else "Offline"
	trang_thai_mang.tooltip_text = thong_bao
	trang_thai_mang.add_theme_color_override(
		"font_color",
		Color(0.55, 1, 0.72, 1) if online else Color(1, 0.48, 0.48, 1)
	)

func _bat_dau_dong_bo(thong_bao: String) -> void:
	_dang_tac_vu = true
	_co_loi_trong_qua_trinh = false
	_thong_tin_loi = ""
	_cap_nhat_nut_tac_vu()
	tien_trinh.value = 0
	trang_thai.text = thong_bao
	trang_thai.add_theme_color_override("font_color", Color(0.8, 0.92, 1, 1))

func _cap_nhat_tien_trinh(hien_tai: int, tong_so: int, ten_file: String) -> void:
	tien_trinh.max_value = maxf(1.0, float(tong_so))
	tien_trinh.value = hien_tai
	trang_thai.text = "Đang xử lý %d/%d: %s" % [hien_tai, tong_so, ten_file]

func _khi_co_loi(noi_dung_loi: String) -> void:
	_co_loi_trong_qua_trinh = true
	_thong_tin_loi = noi_dung_loi
	trang_thai.text = "Lỗi: " + noi_dung_loi
	trang_thai.add_theme_color_override("font_color", Color(1, 0.48, 0.48, 1))

func _khi_dong_bo_hoan_tat(thanh_cong: bool, thong_bao: String) -> void:
	_dang_tac_vu = false
	_cap_nhat_nut_tac_vu()
	var hoan_tat_thanh_cong := thanh_cong and not _co_loi_trong_qua_trinh
	trang_thai.text = ("✔ " if hoan_tat_thanh_cong else "⚠ ") + thong_bao
	if not hoan_tat_thanh_cong and not _thong_tin_loi.is_empty():
		trang_thai.text += "\n" + _thong_tin_loi
	trang_thai.add_theme_color_override(
		"font_color",
		Color(0.55, 1, 0.72, 1) if hoan_tat_thanh_cong else Color(1, 0.7, 0.42, 1)
	)

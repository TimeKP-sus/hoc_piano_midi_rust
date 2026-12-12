extends Control

@onready var panel_chon_loai_bai_hoc: Control = $PanelChonLoaiBaiHoc
@onready var ten_nguoi_dung_lbl: Label = $KhungNguoiDung/HBox/TenNguoiDung_Lbl
@onready var panel_doi_ten: Control = $PanelDoiTen
@onready var input_ten_moi: LineEdit = $PanelDoiTen/PanelChinh/VBox/InputTenMoi
@onready var thong_bao_loi_lbl: Label = $PanelDoiTen/PanelChinh/VBox/ThongBaoLoi_Lbl

var ho_so := HoSoNguoiDung.new()

var tao_sheet_scene: PackedScene = load("res://scene/phantao/TaoSheet.tscn")
var tao_tap_luyen_scene: PackedScene = load("res://scene/phantao/TaoTapSheet.tscn")
var tao_nghe_not_scene: PackedScene = load("res://scene/phantao/TaoNgheNot.tscn")
var tao_tim_not_scene: PackedScene = load("res://scene/phantao/TaoTimNot.tscn")
var tao_video_scene: PackedScene = load("res://scene/phantao/TaoVideo.tscn")
var tao_danh_sach_scene: PackedScene = load("res://scene/phantao/TaoDanhSach.tscn")
var quan_ly_file_scene: PackedScene = load("res://scene/phantao/QuanLyBaiHocJson.tscn")
var quan_ly_nhap_xuat:PackedScene = load("res://scene/QuanLyImportExport.tscn")

func _ready() -> void:
	if get_tree():
		get_tree().set_meta("danh_sach_chuong_dang_chon", "all")
	var cai_dat_reader: Object = ClassDB.instantiate("ManHinhCaiDat")
	if cai_dat_reader:
		var ngon_ngu: String = cai_dat_reader.call("doc_ngon_ngu_luu")
		TranslationServer.set_locale(ngon_ngu)
		cai_dat_reader.free()
	_cap_nhat_hien_thi_ten()

func _cap_nhat_hien_thi_ten() -> void:
	var ten: String = ho_so.lay_ten_nguoi_dung()
	ten_nguoi_dung_lbl.text = tr("MENU_PLAYER_PREFIX") + ten

func _on_btn_mo_doi_ten_pressed() -> void:
	input_ten_moi.text = ho_so.lay_ten_nguoi_dung()
	thong_bao_loi_lbl.text = ""
	panel_doi_ten.visible = true
	input_ten_moi.grab_focus()
	input_ten_moi.select_all()

func _luu_ten_nguoi_dung() -> void:
	var ten_moi := input_ten_moi.text.strip_edges()
	if ten_moi.is_empty():
		thong_bao_loi_lbl.text = tr("MENU_USERNAME_REQUIRED")
		return
	if ho_so.doi_ten_nguoi_dung(ten_moi):
		_cap_nhat_hien_thi_ten()
		panel_doi_ten.visible = false
	else:
		thong_bao_loi_lbl.text = tr("MENU_USERNAME_SAVE_ERROR")

func _on_btn_luu_ten_pressed() -> void:
	_luu_ten_nguoi_dung()

func _on_input_ten_moi_text_submitted(_new_text: String) -> void:
	_luu_ten_nguoi_dung()

func _on_btn_huy_doi_ten_pressed() -> void:
	panel_doi_ten.visible = false

func chuyen_scene(scene: PackedScene):
	get_tree().change_scene_to_packed(scene)

func _on_btn_tao_sheet_goc_button_down() -> void:
	chuyen_scene(tao_sheet_scene)
	pass # Replace with function body.


func _on_btn_tao_tap_luyen_button_down() -> void:
	chuyen_scene(tao_tap_luyen_scene)
	pass # Replace with function body.


func _on_btn_tao_nghe_not_button_down() -> void:
	chuyen_scene(tao_nghe_not_scene)
	pass # Replace with function body.


func _on_btn_tao_tim_not_button_down() -> void:
	chuyen_scene(tao_tim_not_scene)
	pass # Replace with function body.


func _on_btn_tao_video_button_down() -> void:
	chuyen_scene(tao_video_scene)
	pass # Replace with function body.


func _on_btn_tao_danh_sach_button_down() -> void:
	chuyen_scene(tao_danh_sach_scene)
	pass # Replace with function body.


func _on_btn_dong_panel_button_down() -> void:
	panel_chon_loai_bai_hoc.visible = false
	pass # Replace with function body.


func _on_tao_bai_hoc_button_down() -> void:
	panel_chon_loai_bai_hoc.visible = true
	pass # Replace with function body.


func _on_btn_quan_ly_file_button_down() -> void:
	chuyen_scene(quan_ly_file_scene)
	pass # Replace with function body.


func _on_btn_quan_ly_nhap_xuat_button_down() -> void:
	chuyen_scene(quan_ly_nhap_xuat)
	pass # Replace with function body.

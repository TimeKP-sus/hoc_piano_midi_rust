extends DanhSachBaiHoc

@onready var ds_bai_hoc: VBoxContainer = $menu_giua/ScrollContainer/DanhSachBaiHoc
@onready var danh_sach_chuong: VBoxContainer = $menu_trai/ScrollContainer/DanhSachChuong
@onready var tieu_de_chuong_giua: Label = $menu_giua/TieuDeChuongDangChon

@onready var thong_tin: RichTextLabel = $menu_phai/thong_tin
@onready var tim_kiem: TextEdit = $menu_tren/tim_kiem
@onready var quay_lai_btn: Button = $quay_lai


@onready var loc_loai_opt: OptionButton = $menu_tren/BoLoc/LocLoaiBai_Option
@onready var sap_xep_opt: OptionButton = $menu_tren/BoLoc/SapXep_Option
@onready var dat_lai_btn: Button = $menu_tren/BoLoc/DatLaiLoc_Btn

@onready var btn_mo_panel_chuong: Button = $menu_trai/Btn_MoPanelChuong
@onready var panel_tong_chuong: ColorRect = $PanelTongChuong
@onready var thong_ke_chuong_lbl: Label = $PanelTongChuong/KhungChinh/VBox/HangTieuDe/ThongKeChuong_Lbl
@onready var btn_tat_ca_bai_hoc: Button = $PanelTongChuong/KhungChinh/VBox/HangTieuDe/Btn_TatCaBaiHoc
@onready var btn_dong_panel_chuong: Button = $PanelTongChuong/KhungChinh/VBox/HangTieuDe/Btn_DongPanelChuong
@onready var tim_kiem_chuong_input: LineEdit = $PanelTongChuong/KhungChinh/VBox/HangBoLoc/TimKiemChuong_Input
@onready var loc_chuong_opt: OptionButton = $PanelTongChuong/KhungChinh/VBox/HangBoLoc/LocChuong_Opt
@onready var sap_xep_chuong_opt: OptionButton = $PanelTongChuong/KhungChinh/VBox/HangBoLoc/SapXepChuong_Opt
@onready var btn_dat_lai_loc_chuong: Button = $PanelTongChuong/KhungChinh/VBox/HangBoLoc/Btn_DatLaiLocChuong
@onready var luoi_chuong: GridContainer = $PanelTongChuong/KhungChinh/VBox/ScrollChuong/LuoiChuong

const META_CHUONG_DANG_CHON := "danh_sach_chuong_dang_chon"

var chuong_button: PackedScene = preload("res://scene/menu/chuong_button.tscn")
var bai_hoc_panel: PackedScene = preload("res://scene/menu/bai_hoc_panel.tscn")

func _ready() -> void:
	if loc_loai_opt and loc_loai_opt.item_count == 5:
		loc_loai_opt.add_item(tr("DANHSACH_MODE_VIDEO"), 5)

	# Kết nối sự kiện cho các bộ lọc và nút quay lại
	if loc_loai_opt:
		loc_loai_opt.item_selected.connect(_khi_thay_doi_bo_loc)
	if sap_xep_opt:
		sap_xep_opt.item_selected.connect(_khi_thay_doi_bo_loc)
	if dat_lai_btn:
		dat_lai_btn.pressed.connect(dat_lai_bo_loc)
	if quay_lai_btn and not quay_lai_btn.pressed.is_connected(_on_quay_lai_pressed):
		quay_lai_btn.pressed.connect(_on_quay_lai_pressed)

	if btn_mo_panel_chuong:
		btn_mo_panel_chuong.pressed.connect(_mo_panel_tong_chuong)
	if btn_dong_panel_chuong:
		btn_dong_panel_chuong.pressed.connect(_dong_panel_tong_chuong)
	if btn_tat_ca_bai_hoc:
		btn_tat_ca_bai_hoc.pressed.connect(_chon_tat_ca_tu_panel)
	if tim_kiem_chuong_input:
		tim_kiem_chuong_input.text_changed.connect(func(_t: String): _cap_nhat_panel_tong_chuong())
	if loc_chuong_opt:
		loc_chuong_opt.item_selected.connect(func(_i: int): _cap_nhat_panel_tong_chuong())
	if sap_xep_chuong_opt:
		sap_xep_chuong_opt.item_selected.connect(func(_i: int): _cap_nhat_panel_tong_chuong())
	if btn_dat_lai_loc_chuong:
		btn_dat_lai_loc_chuong.pressed.connect(_dat_lai_bo_loc_chuong)

	cat_nhat_danh_sach_chuong()
	var chuong_luu := lay_chuong_dang_chon()
	if chuong_luu != "all" and co_chuong_trong_danh_sach(chuong_luu):
		cat_nhat_danh_sach_bai_hoc(chuong_luu)
		danh_dau_chuong_dang_chon(chuong_luu)
	else:
		luu_chuong_dang_chon("all")
		lay_tat_ca_bai_hoc()
		danh_dau_chuong_dang_chon("all")


func cat_nhat_danh_sach_chuong() -> void:
	for child in danh_sach_chuong.get_children():
		child.queue_free()

	var ds = lay_danh_sach_chuong()
	var chuong_all: ChuongButton = chuong_button.instantiate()
	chuong_all.name = "all"
	chuong_all.ten_chuong = tr("DANHSACH_ALL_LESSONS")
	danh_sach_chuong.add_child(chuong_all)

	for i in ds:
		var chuong: ChuongButton = chuong_button.instantiate()
		chuong.ten_chuong = i.ten_chuong
		chuong.ten_file = i.ten_file
		danh_sach_chuong.add_child(chuong)


func luu_chuong_dang_chon(ten_file_chon: String) -> void:
	if get_tree():
		get_tree().set_meta(META_CHUONG_DANG_CHON, ten_file_chon)


func lay_chuong_dang_chon() -> String:
	if get_tree() and get_tree().has_meta(META_CHUONG_DANG_CHON):
		return str(get_tree().get_meta(META_CHUONG_DANG_CHON, "all"))
	return "all"


func co_chuong_trong_danh_sach(ten_file: String) -> bool:
	for nut in danh_sach_chuong.get_children():
		if nut is ChuongButton and nut.ten_file == ten_file:
			return true
	return false


func danh_dau_chuong_dang_chon(ten_file_chon: String) -> void:
	luu_chuong_dang_chon(ten_file_chon)
	var scroll_chuong := get_node_or_null("menu_trai/ScrollContainer") as ScrollContainer
	for nut in danh_sach_chuong.get_children():
		if nut is ChuongButton:
			var dang_chon = (ten_file_chon == "all" and nut.name == "all") or (nut.ten_file == ten_file_chon)
			nut.modulate = Color(1.15, 1.15, 0.85, 1.0) if dang_chon else Color(1, 1, 1, 1)
			if dang_chon:
				if tieu_de_chuong_giua:
					tieu_de_chuong_giua.text = nut.ten_chuong
					tieu_de_chuong_giua.tooltip_text = nut.ten_chuong
				if scroll_chuong:
					scroll_chuong.call_deferred("ensure_control_visible", nut)


func xoa_danh_sach_bai_hoc() -> void:
	for i in ds_bai_hoc.get_children():
		ds_bai_hoc.remove_child(i)
		i.queue_free()


func tao_the_bai_hoc(so_thu_tu: int, du_lieu: Dictionary) -> void:
	var bh: BaiHocPanel = bai_hoc_panel.instantiate()
	bh.so = str(so_thu_tu)
	bh.ten = du_lieu.get("ten_bai_hoc", tr("DANHSACH_UNNAMED_LESSON"))
	bh.loai_bai_hoc = du_lieu.get("loai_bai_hoc", "")
	bh.bai_hoc_path = du_lieu.get("duong_dan", "")
	bh.nguoi_tao = du_lieu.get("nguoi_tao", "TimeKP")
	ds_bai_hoc.add_child(bh)


func lay_tat_ca_bai_hoc() -> void:
	xoa_danh_sach_bai_hoc()
	var danh_sach_chuong_json: Array[Dictionary] = lay_danh_sach_chuong()
	var so = 1

	for chuong in danh_sach_chuong_json:
		var ds_bai_hoc_trong_chuong = lay_json_bai_hoc(chuong.ten_file)
		for bai in ds_bai_hoc_trong_chuong:
			tao_the_bai_hoc(so, bai)
			so += 1

	ap_dung_bo_loc()


func cat_nhat_danh_sach_bai_hoc(ten_file: String) -> void:
	xoa_danh_sach_bai_hoc()
	var ds = lay_json_bai_hoc(ten_file)
	var so = 1
	for bai in ds:
		tao_the_bai_hoc(so, bai)
		so += 1

	ap_dung_bo_loc()


func _on_tim_kiem_text_changed() -> void:
	ap_dung_bo_loc()


func _khi_thay_doi_bo_loc(_index: int) -> void:
	ap_dung_bo_loc()


func ap_dung_bo_loc() -> void:
	var tu_khoa: String = tim_kiem.text.strip_edges().to_lower() if tim_kiem else ""
	var che_do_chon: int = loc_loai_opt.selected if loc_loai_opt else 0
	var kieu_sap_xep: int = sap_xep_opt.selected if sap_xep_opt else 0

	var cac_panel: Array = []
	for child in ds_bai_hoc.get_children():
		if child is BaiHocPanel:
			cac_panel.append(child)

	# 1. Lọc theo từ khóa và loại bài học
	for bh: BaiHocPanel in cac_panel:
		var khop_tu_khoa: bool = tu_khoa.is_empty() or (tu_khoa in bh.ten.to_lower()) or (tu_khoa in bh.nguoi_tao.to_lower())
		var khop_loai: bool = true

		match che_do_chon:
			1: khop_loai = (bh.loai_bai_hoc == "choi_sheet")
			2: khop_loai = (bh.loai_bai_hoc == "tap_luyen_sheet" or bh.loai_bai_hoc == "luyen_tap_sheet")
			3: khop_loai = (bh.loai_bai_hoc == "nghe_va_doan_not")
			4: khop_loai = (bh.loai_bai_hoc == "tim_not")
			5: khop_loai = (bh.loai_bai_hoc == "xem_video")
			_: khop_loai = true

		bh.visible = khop_tu_khoa and khop_loai

	# 2. Sắp xếp thứ tự các thẻ bài học
	match kieu_sap_xep:
		0: # Mặc định theo số thứ tự ban đầu
			cac_panel.sort_custom(func(a: BaiHocPanel, b: BaiHocPanel): return a.so.to_int() < b.so.to_int())
		1: # Tên A -> Z
			cac_panel.sort_custom(func(a: BaiHocPanel, b: BaiHocPanel): return a.ten.naturalnocasecmp_to(b.ten) < 0)
		2: # Tên Z -> A
			cac_panel.sort_custom(func(a: BaiHocPanel, b: BaiHocPanel): return a.ten.naturalnocasecmp_to(b.ten) > 0)

	for idx in range(cac_panel.size()):
		ds_bai_hoc.move_child(cac_panel[idx], idx)


func dat_lai_bo_loc() -> void:
	if tim_kiem:
		tim_kiem.text = ""
	if loc_loai_opt:
		loc_loai_opt.select(0)
	if sap_xep_opt:
		sap_xep_opt.select(0)
	ap_dung_bo_loc()


func _on_quay_lai_pressed() -> void:
	luu_chuong_dang_chon("all")
	get_tree().change_scene_to_file("res://scene/menu/MenuChinh.tscn")


# ================= PANEL TỔNG CÁC CHƯƠNG =================

func _mo_panel_tong_chuong() -> void:
	if panel_tong_chuong:
		panel_tong_chuong.visible = true
		_cap_nhat_panel_tong_chuong()
		if tim_kiem_chuong_input:
			tim_kiem_chuong_input.grab_focus()


func _dong_panel_tong_chuong() -> void:
	if panel_tong_chuong:
		panel_tong_chuong.visible = false


func _chon_tat_ca_tu_panel() -> void:
	lay_tat_ca_bai_hoc()
	danh_dau_chuong_dang_chon("all")
	_dong_panel_tong_chuong()


func _chon_chuong_tu_panel(ten_file_chuong: String) -> void:
	cat_nhat_danh_sach_bai_hoc(ten_file_chuong)
	danh_dau_chuong_dang_chon(ten_file_chuong)
	_dong_panel_tong_chuong()


func _dat_lai_bo_loc_chuong() -> void:
	if tim_kiem_chuong_input:
		tim_kiem_chuong_input.text = ""
	if loc_chuong_opt:
		loc_chuong_opt.select(0)
	if sap_xep_chuong_opt:
		sap_xep_chuong_opt.select(0)
	_cap_nhat_panel_tong_chuong()


func _cap_nhat_panel_tong_chuong() -> void:
	if not luoi_chuong:
		return
	for child in luoi_chuong.get_children():
		child.queue_free()

	var tu_khoa := tim_kiem_chuong_input.text if tim_kiem_chuong_input else ""
	var che_do := loc_chuong_opt.selected if loc_chuong_opt else 0
	var sap_xep := sap_xep_chuong_opt.selected if sap_xep_chuong_opt else 0

	var ds: Array = loc_danh_sach_chuong(tu_khoa, che_do, sap_xep)
	if thong_ke_chuong_lbl:
		thong_ke_chuong_lbl.text = "%d chương" % ds.size()

	if ds.is_empty():
		var trong := Label.new()
		trong.text = "Không tìm thấy chương nào phù hợp với bộ lọc."
		trong.add_theme_font_size_override("font_size", 20)
		trong.add_theme_color_override("font_color", Color(0.8, 0.9, 1.0, 0.85))
		luoi_chuong.add_child(trong)
		return

	var chuong_hien_tai := lay_chuong_dang_chon()
	for item in ds:
		luoi_chuong.add_child(_tao_the_chuong(item, chuong_hien_tai))


func _tao_the_chuong(item: Dictionary, chuong_hien_tai: String) -> PanelContainer:
	var ten_file: String = str(item.get("ten_file", ""))
	var ten_chuong: String = str(item.get("ten_chuong", ""))
	var tong_bai: int = int(item.get("tong_bai", 0))
	var da_xong: int = int(item.get("so_bai_hoan_thanh", 0))
	var ti_le: float = float(item.get("ti_le_hoan_thanh", 0.0))
	var dang_chon := (ten_file == chuong_hien_tai)

	var card := PanelContainer.new()
	card.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	card.custom_minimum_size = Vector2(0, 152)

	var style := StyleBoxFlat.new()
	style.bg_color = Color(0.05, 0.25, 0.42, 0.95) if dang_chon else Color(0.03, 0.16, 0.28, 0.95)
	style.border_width_left = 2
	style.border_width_top = 2
	style.border_width_right = 2
	style.border_width_bottom = 3
	style.border_color = Color(1.0, 0.88, 0.35, 1.0) if dang_chon else Color(0.35, 0.72, 0.96, 0.75)
	style.corner_radius_top_left = 14
	style.corner_radius_top_right = 14
	style.corner_radius_bottom_right = 14
	style.corner_radius_bottom_left = 14
	style.content_margin_left = 18
	style.content_margin_top = 14
	style.content_margin_right = 18
	style.content_margin_bottom = 14
	card.add_theme_stylebox_override("panel", style)

	var vbox := VBoxContainer.new()
	vbox.add_theme_constant_override("separation", 8)
	card.add_child(vbox)

	var lbl_ten : Label = Label.new()
	lbl_ten.text = ("★ " + ten_chuong) if dang_chon else ten_chuong
	lbl_ten.tooltip_text = ten_chuong
	lbl_ten.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	lbl_ten.add_theme_font_size_override("font_size", 21)
	lbl_ten.add_theme_color_override("font_color", Color(1.0, 0.92, 0.55, 1.0) if dang_chon else Color(0.95, 0.98, 1.0, 1.0))
	vbox.add_child(lbl_ten)

	var thanh_phan: Array[String] = []
	var so_sheet := int(item.get("so_choi_sheet", 0))
	var so_lt := int(item.get("so_luyen_tap", 0))
	var so_nghe := int(item.get("so_nghe_not", 0))
	var so_tim := int(item.get("so_tim_not", 0))
	var so_video := int(item.get("so_video", 0))
	if so_sheet > 0: thanh_phan.append("🎼 %d Sheet" % so_sheet)
	if so_lt > 0: thanh_phan.append("🎯 %d Luyện tập" % so_lt)
	if so_nghe > 0: thanh_phan.append("👂 %d Nghe nốt" % so_nghe)
	if so_tim > 0: thanh_phan.append("🎹 %d Tìm nốt" % so_tim)
	if so_video > 0: thanh_phan.append("🎬 %d Video" % so_video)

	var lbl_chi_tiet := Label.new()
	lbl_chi_tiet.text = "%d bài  •  %s" % [tong_bai, "  |  ".join(PackedStringArray(thanh_phan))] if not thanh_phan.is_empty() else "%d bài" % tong_bai
	lbl_chi_tiet.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	lbl_chi_tiet.add_theme_font_size_override("font_size", 15)
	lbl_chi_tiet.add_theme_color_override("font_color", Color(0.76, 0.9, 1.0, 0.92))
	vbox.add_child(lbl_chi_tiet)

	var hang_duoi : HBoxContainer = HBoxContainer.new()
	hang_duoi.add_theme_constant_override("separation", 12)
	vbox.add_child(hang_duoi)

	var cot_tien_do := VBoxContainer.new()
	cot_tien_do.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	cot_tien_do.add_theme_constant_override("separation", 4)
	hang_duoi.add_child(cot_tien_do)

	var lbl_tien_do := Label.new()
	lbl_tien_do.text = "Hoàn thành: %d/%d bài (%.0f%%)" % [da_xong, tong_bai, ti_le]
	lbl_tien_do.add_theme_font_size_override("font_size", 14)
	lbl_tien_do.add_theme_color_override("font_color", Color(0.55, 1.0, 0.72, 1.0) if (tong_bai > 0 and da_xong >= tong_bai) else Color(0.88, 0.94, 1.0, 0.9))
	cot_tien_do.add_child(lbl_tien_do)

	var pb :ProgressBar= ProgressBar.new()
	pb.custom_minimum_size = Vector2(0, 16)
	pb.max_value = 100.0
	pb.value = ti_le
	pb.show_percentage = false
	cot_tien_do.add_child(pb)

	var btn_mo :Button= Button.new()
	btn_mo.custom_minimum_size = Vector2(145, 40)
	btn_mo.text = "Đang chọn" if dang_chon else "Mở chương"
	btn_mo.add_theme_font_size_override("font_size", 16)
	btn_mo.pressed.connect(func(): _chon_chuong_tu_panel(ten_file))
	hang_duoi.add_child(btn_mo)

	return card

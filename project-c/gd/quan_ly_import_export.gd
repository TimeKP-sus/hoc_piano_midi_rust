extends Control

@onready var btn_mo_thu_muc_app: Button = $ThanhTren/HBox/Btn_MoThuMucApp
@onready var btn_ve_menu: Button = $ThanhTren/HBox/Btn_VeMenu

# --- Khối Import ---
@onready var duong_dan_import_input: LineEdit = $KhungImport/VBox/HangChonNguon/DuongDanImport_Input
@onready var btn_chon_thu_muc_import: Button = $KhungImport/VBox/HangChonNguon/Btn_ChonThuMucImport
@onready var btn_quet_import: Button = $KhungImport/VBox/HangChonNguon/Btn_QuetImport
@onready var ghi_de_check: CheckButton = $KhungImport/VBox/HangTuyChonImport/GhiDe_Check
@onready var thong_ke_import_lbl: Label = $KhungImport/VBox/HangTuyChonImport/ThongKeImport_Lbl
@onready var danh_sach_xem_truoc: ItemList = $KhungImport/VBox/DanhSachXemTruoc
@onready var trang_thai_import_lbl: Label = $KhungImport/VBox/TrangThaiImport_Lbl
@onready var btn_thuc_hien_import: Button = $KhungImport/VBox/Btn_ThucHienImport

# --- Khối Export ---
@onready var che_do_export_opt: OptionButton = $KhungExport/VBox/CheDoExport_Opt
@onready var hang_chuong: VBoxContainer = $KhungExport/VBox/HangChuong
@onready var chon_chuong_opt: OptionButton = $KhungExport/VBox/HangChuong/ChonChuong_Opt
@onready var ten_goi_input: LineEdit = $KhungExport/VBox/TenGoi_Input
@onready var duong_dan_export_input: LineEdit = $KhungExport/VBox/HangChonDich/DuongDanExport_Input
@onready var btn_chon_thu_muc_export: Button = $KhungExport/VBox/HangChonDich/Btn_ChonThuMucExport
@onready var nhat_ky_export: TextEdit = $KhungExport/VBox/NhatKyExport
@onready var btn_thuc_hien_export: Button = $KhungExport/VBox/Btn_ThucHienExport

@onready var hop_thoai_import: FileDialog = $HopThoaiImport
@onready var hop_thoai_export: FileDialog = $HopThoaiExport

var ql_import: QuanLyImport
var ql_export: QuanLyExport
var ds_chuong_export: Array = []

func _ready() -> void:
	ql_import = QuanLyImport.new()
	ql_export = QuanLyExport.new()

	btn_thuc_hien_import.disabled = true

	# Cài đặt chế độ Export
	che_do_export_opt.clear()
	che_do_export_opt.add_item(tr("IMPORTEXPORT_MODE_ALL"), 0)
	che_do_export_opt.add_item(tr("IMPORTEXPORT_MODE_CHAPTER"), 1)
	che_do_export_opt.select(0)
	hang_chuong.visible = false

	# Gợi ý thư mục Desktop / Documents làm nơi lưu Export mặc định
	duong_dan_export_input.text = OS.get_system_dir(OS.SYSTEM_DIR_DESKTOP)

	# Kết nối sự kiện
	btn_mo_thu_muc_app.pressed.connect(_khi_mo_thu_muc_app)
	btn_ve_menu.pressed.connect(func(): get_tree().change_scene_to_file("res://scene/menu/MenuChinh.tscn"))

	btn_chon_thu_muc_import.pressed.connect(func(): hop_thoai_import.popup_centered())
	hop_thoai_import.dir_selected.connect(_khi_chon_thu_muc_import)
	btn_quet_import.pressed.connect(_quet_xem_truoc_import)
	btn_thuc_hien_import.pressed.connect(_khi_bam_import)

	che_do_export_opt.item_selected.connect(_khi_doi_che_do_export)
	btn_chon_thu_muc_export.pressed.connect(func(): hop_thoai_export.popup_centered())
	hop_thoai_export.dir_selected.connect(func(dir_path: String): duong_dan_export_input.text = dir_path)
	btn_thuc_hien_export.pressed.connect(_khi_bam_export)

	# Hỗ trợ kéo thả trực tiếp thư mục vào cửa sổ ứng dụng để Import
	get_viewport().files_dropped.connect(_khi_keo_tha_thu_muc)

	_tai_danh_sach_chuong_export()
	_bao_import(tr("IMPORTEXPORT_STATUS_APP_TARGET") % ql_import.lay_thu_muc_bai_hoc_app(), Color(0.75, 0.92, 1))

# ================= XỬ LÝ IMPORT =================

func _khi_keo_tha_thu_muc(files: PackedStringArray) -> void:
	if files.is_empty():
		return
	var p := files[0]
	if DirAccess.dir_exists_absolute(p):
		duong_dan_import_input.text = p
		_quet_xem_truoc_import()

func _khi_chon_thu_muc_import(dir_path: String) -> void:
	duong_dan_import_input.text = dir_path
	_quet_xem_truoc_import()

func _quet_xem_truoc_import() -> void:
	var path := duong_dan_import_input.text.strip_edges()
	danh_sach_xem_truoc.clear()
	btn_thuc_hien_import.disabled = true

	if path.is_empty():
		_bao_import(tr("IMPORTEXPORT_STATUS_PICK_SOURCE"), Color(1, 0.78, 0.45))
		return

	var kq: Dictionary = ql_import.kiem_tra_thu_muc_import(path)
	var hop_le: bool = bool(kq.get("hop_le", false))
	var thong_bao: String = str(kq.get("thong_bao", ""))

	if not hop_le:
		thong_ke_import_lbl.text = tr("IMPORTEXPORT_STATUS_NO_VALID_FILES")
		_bao_import("❌ " + thong_bao, Color(1, 0.45, 0.45))
		return

	var chi_tiet: Array = kq.get("chi_tiet", [])
	for item in chi_tiet:
		var tm: String = str(item["thu_muc"])
		var ten: String = str(item["ten_file"])
		var ok: bool = bool(item["hop_le"])
		var trung: bool = bool(item["da_ton_tai"])
		var ly_do: String = str(item["ly_do"])

		var icon := "✔"
		var mau := Color(0.55, 1.0, 0.72)
		if not ok:
			icon = "✖"
			mau = Color(1.0, 0.48, 0.48)
		elif trung:
			icon = "⚠"
			mau = Color(1.0, 0.85, 0.42)

		var idx := danh_sach_xem_truoc.add_item("%s [%s] %s  —  %s" % [icon, tm, ten, ly_do])
		danh_sach_xem_truoc.set_item_custom_fg_color(idx, mau)

	thong_ke_import_lbl.text = tr("IMPORTEXPORT_STATUS_IMPORT_STATS") % [
		int(kq.get("tong_hop_le", 0)),
		int(kq.get("tong_trung", 0)),
		int(kq.get("tong_loi", 0)),
	]
	btn_thuc_hien_import.disabled = false
	_bao_import("✔ " + thong_bao, Color(0.55, 1.0, 0.72))

func _khi_bam_import() -> void:
	var path := duong_dan_import_input.text.strip_edges()
	if path.is_empty():
		return

	var kq: Dictionary = ql_import.thuc_hien_import(path, ghi_de_check.button_pressed)
	var ok: bool = bool(kq.get("thanh_cong", false))
	var thong_bao: String = str(kq.get("thong_bao", ""))

	if ok:
		_bao_import("✔ " + thong_bao, Color(0.45, 1.0, 0.65))
		_tai_danh_sach_chuong_export()
		_quet_xem_truoc_import()
		_bao_import("✔ " + thong_bao, Color(0.45, 1.0, 0.65))
	else:
		_bao_import("❌ " + thong_bao, Color(1.0, 0.45, 0.45))

# ================= XỬ LÝ EXPORT =================

func _tai_danh_sach_chuong_export() -> void:
	ds_chuong_export = ql_export.lay_danh_sach_chuong()
	chon_chuong_opt.clear()
	if ds_chuong_export.is_empty():
		chon_chuong_opt.add_item(tr("IMPORTEXPORT_STATUS_NO_CHAPTERS"), 0)
		return
	for i in range(ds_chuong_export.size()):
		var item = ds_chuong_export[i]
		chon_chuong_opt.add_item("%s (%s)" % [item["ten_chuong"], item["ten_file"]], i)

func _khi_doi_che_do_export(idx: int) -> void:
	hang_chuong.visible = (idx == 1)
	if idx == 1 and not ds_chuong_export.is_empty():
		var ten_file: String = str(ds_chuong_export[maxi(0, chon_chuong_opt.selected)]["ten_file"])
		ten_goi_input.text = "goi_" + ten_file.get_basename()
	elif idx == 0:
		ten_goi_input.text = "goi_bai_hoc_piano"

func _khi_bam_export() -> void:
	var dich := duong_dan_export_input.text.strip_edges()
	var ten_goi := ten_goi_input.text.strip_edges()
	if dich.is_empty():
		nhat_ky_export.text = tr("IMPORTEXPORT_STATUS_DESTINATION_REQUIRED")
		return

	var kq: Dictionary
	if che_do_export_opt.selected == 0:
		kq = ql_export.export_toan_bo(dich, ten_goi)
	else:
		if ds_chuong_export.is_empty():
			nhat_ky_export.text = tr("IMPORTEXPORT_STATUS_NO_CHAPTER_TO_EXPORT")
			return
		var idx := maxi(0, chon_chuong_opt.selected)
		var ten_file_chuong: String = str(ds_chuong_export[idx]["ten_file"])
		kq = ql_export.export_theo_chuong(ten_file_chuong, dich, ten_goi)

	var lines: PackedStringArray = []
	var ok: bool = bool(kq.get("thanh_cong", false))
	lines.append(("✅ " if ok else "❌ ") + str(kq.get("thong_bao", "")))

	var canh_bao: Array = kq.get("canh_bao", [])
	if not canh_bao.is_empty():
		lines.append("")
		lines.append(tr("IMPORTEXPORT_STATUS_WARNINGS") % canh_bao.size())
		for cb in canh_bao:
			lines.append("  - " + str(cb))

	nhat_ky_export.text = "\n".join(lines)

	# Mở thư mục vừa xuất nếu thành công
	if ok and kq.has("duong_dan_goi"):
		OS.shell_open(str(kq["duong_dan_goi"]))

# ================= TIỆN ÍCH =================

func _khi_mo_thu_muc_app() -> void:
	var p: String = ql_import.lay_thu_muc_bai_hoc_app()
	if not DirAccess.dir_exists_absolute(p):
		DirAccess.make_dir_recursive_absolute(p)
	OS.shell_open(p)

func _bao_import(noi_dung: String, mau: Color) -> void:
	trang_thai_import_lbl.text = noi_dung
	trang_thai_import_lbl.add_theme_color_override("font_color", mau)

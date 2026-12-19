extends Control
class_name HuongDanChoi

const SCENE_MENU_CHINH := "res://scene/menu/MenuChinh.tscn"

const TOPIC_KEYS := [
	"GUIDE_BODY_START",
	"GUIDE_BODY_MODES",
	"GUIDE_BODY_NOTES",
	"GUIDE_BODY_FINGERS",
	"GUIDE_BODY_EDITORS",
	"GUIDE_BODY_SETTINGS",
]

@onready var nut_quay_lai: Button = $KhungNoiDung/VBox/ThanhTieuDe/HBox/NutQuayLai
@onready var cuon_noi_dung: ScrollContainer = $KhungNoiDung/VBox/NoiDungChinh/KhungBoGoc/LeTrong/CuonNoiDung
@onready var bang_mau_ngon: PanelContainer = $KhungNoiDung/VBox/NoiDungChinh/KhungBoGoc/LeTrong/CuonNoiDung/NoiDungVBox/BangMauNgon
@onready var noi_dung_hd: RichTextLabel = $KhungNoiDung/VBox/NoiDungChinh/KhungBoGoc/LeTrong/CuonNoiDung/NoiDungVBox/NoiDungHuongDan

@onready var btn_bat_dau: Button = $KhungNoiDung/VBox/NoiDungChinh/ThanhMucLuc/VBox/BtnBatDau
@onready var btn_che_do_hoc: Button = $KhungNoiDung/VBox/NoiDungChinh/ThanhMucLuc/VBox/BtnCheDoHoc
@onready var btn_not_va_ky_tu: Button = $KhungNoiDung/VBox/NoiDungChinh/ThanhMucLuc/VBox/BtnNotVaKyTu
@onready var btn_mau_ngon: Button = $KhungNoiDung/VBox/NoiDungChinh/ThanhMucLuc/VBox/BtnMauNgon
@onready var btn_soan_bai: Button = $KhungNoiDung/VBox/NoiDungChinh/ThanhMucLuc/VBox/BtnSoanBai
@onready var btn_cai_dat: Button = $KhungNoiDung/VBox/NoiDungChinh/ThanhMucLuc/VBox/BtnCaiDat

var cac_nut_muc: Array[Button] = []
var _muc_hien_tai := 0

func _ready() -> void:
	cac_nut_muc.assign([btn_bat_dau, btn_che_do_hoc, btn_not_va_ky_tu, btn_mau_ngon, btn_soan_bai, btn_cai_dat])
	for i in range(cac_nut_muc.size()):
		var idx := i
		cac_nut_muc[i].pressed.connect(func(): _hien_thi_muc(idx))
	nut_quay_lai.pressed.connect(_on_quay_lai)
	_hien_thi_muc(0)

func _unhandled_input(event: InputEvent) -> void:
	if event is InputEventKey and event.pressed and not event.echo:
		if event.keycode == KEY_ESCAPE:
			get_viewport().set_input_as_handled()
			_on_quay_lai()
		elif event.keycode >= KEY_1 and event.keycode <= KEY_6:
			var idx: int = int(event.keycode) - int(KEY_1)
			if idx >= 0 and idx < cac_nut_muc.size():
				get_viewport().set_input_as_handled()
				_hien_thi_muc(idx)

func _hien_thi_muc(chi_so: int) -> void:
	if chi_so < 0 or chi_so >= TOPIC_KEYS.size():
		push_error("Mục hướng dẫn không hợp lệ: %d" % chi_so)
		return
	_muc_hien_tai = chi_so
	for i in range(cac_nut_muc.size()):
		cac_nut_muc[i].theme_type_variation = &"BtnGreen" if i == chi_so else &""
	bang_mau_ngon.visible = (chi_so == 3)
	noi_dung_hd.text = tr(TOPIC_KEYS[chi_so]).replace("\\n", "\n")
	cuon_noi_dung.scroll_vertical = 0

func _on_quay_lai() -> void:
	var ket_qua := get_tree().change_scene_to_file(SCENE_MENU_CHINH)
	if ket_qua != OK:
		push_error("Không thể mở menu chính: %s" % error_string(ket_qua))

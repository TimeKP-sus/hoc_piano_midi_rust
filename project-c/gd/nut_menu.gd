extends Control

@onready var menu: Control = $Menu
@onready var nut_menu_btn: Button = get_node_or_null("nut_menu")
@onready var quan_ly_sheet: Node = get_node_or_null("../QuanLySheet")

var dang_mo: bool = false
var vt_ban_dau: Vector2 = Vector2(0.0, -80.0)
var vt_dang_mo: Vector2 = Vector2(0.0, -5.0)
var menu_tween: Tween = null

func _ready() -> void:
	menu.position = vt_ban_dau
	if nut_menu_btn:
		if nut_menu_btn.tooltip_text.is_empty():
			nut_menu_btn.tooltip_text = "Menu (Esc)"
		elif not nut_menu_btn.tooltip_text.contains("Esc"):
			nut_menu_btn.tooltip_text += " (Esc)"

	var nut_bat_dau = get_node_or_null("Menu/bat_dau")
	if nut_bat_dau and nut_bat_dau.get("path_scene_den") == null:
		nut_bat_dau.set("path_scene_den", load("res://scene/menu/MenuChinh.tscn"))
		
	var nut_quay_lai = get_node_or_null("Menu/quay_lai")
	if nut_quay_lai and nut_quay_lai.get("path_scene_den") == null:
		nut_quay_lai.set("path_scene_den", load("res://scene/menu/DanhSachBaiHoc.tscn"))
		nut_quay_lai.set("loai_nut", "chuyen scene")
	var parent_node = get_parent()
	if parent_node and parent_node.name == "ChoiSheet" and parent_node.phan_luyen_tap == false:
		for path in ["Menu/bat_tat_nhip", "Menu/che_do_cho", "Menu/to_mau_phim", "Menu/huong_dan_dat_tay"]:
			var item = get_node_or_null(path)
			if item:
				item.visible = false

func _co_hop_thoai_dang_mo() -> bool:
	var parent_node = get_parent()
	if parent_node == null:
		return false
	for child in parent_node.get_children():
		if child is Window and child.visible:
			return true
	var nen_tong_ket = parent_node.get_node_or_null("nen_tong_ket")
	if nen_tong_ket and nen_tong_ket.visible:
		return true
	return false

func _input(event: InputEvent) -> void:
	if not (event is InputEventKey):
		return
	var key_event := event as InputEventKey
	if not key_event.pressed or key_event.echo or key_event.keycode != KEY_ESCAPE:
		return

	var vp := get_viewport()
	if vp:
		var focus := vp.gui_get_focus_owner()
		if focus and (focus is LineEdit or focus is TextEdit or focus is SpinBox):
			focus.release_focus()
			vp.set_input_as_handled()
			return

	if _co_hop_thoai_dang_mo():
		return

	_on_nut_menu_button_down()
	if vp:
		vp.set_input_as_handled()

func _on_nut_menu_button_down() -> void:
	if menu_tween and menu_tween.is_valid():
		menu_tween.kill()
	menu_tween = create_tween()
	var parent_node = get_parent()

	if not dang_mo:
		if quan_ly_sheet != null:
			quan_ly_sheet.da_dung = true
		if parent_node and parent_node.has_method("dat_tam_dung_tu_menu"):
			parent_node.call("dat_tam_dung_tu_menu", true)
		if parent_node and parent_node.has_method("huy_phat_am_thanh"):
			parent_node.call("huy_phat_am_thanh")
		menu_tween.tween_property(menu, "position", vt_dang_mo, 0.4)\
			.set_trans(Tween.TRANS_ELASTIC)\
			.set_ease(Tween.EASE_OUT)
		dang_mo = true
	else:
		if quan_ly_sheet != null:
			quan_ly_sheet.da_dung = false
		if parent_node and parent_node.has_method("dat_tam_dung_tu_menu"):
			parent_node.call("dat_tam_dung_tu_menu", false)
		menu_tween.tween_property(menu, "position", vt_ban_dau, 0.25)\
			.set_trans(Tween.TRANS_CUBIC)\
			.set_ease(Tween.EASE_IN)
		dang_mo = false

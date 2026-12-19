extends Panel

@onready var choi_sheet: ChoiSheet = $"../.."
@onready var quan_ly_sheet: QuanLySheet = $"../../QuanLySheet"

@onready var nen_tong_ket: Panel = $".."
@onready var ten: Label = $ten
@onready var tac_gia: Label = $tac_gia
@onready var nguoi_tao: Label = $nguoi_tao
@onready var diem: Label = $diem
@onready var diem_cu: Label = $diem_cu
@onready var tot: Label = $tot
@onready var kha: Label = $kha
@onready var trat: Label = $trat
@onready var sai: Label = $sai
@onready var danh_gia: Label = $danh_gia
@onready var do_chinh_xac: Label = $do_chinh_xac
@onready var ve_ds_btn: Button = $ve_ds

func _ready() -> void:
	nen_tong_ket.hide()

func _on_choi_lai_button_down() -> void:
	var cay_thu_muc = get_tree()
	var goc = cay_thu_muc.root
	
	if choi_sheet.che_do_choi_thu:
		var tao_tap_scene = cay_thu_muc.current_scene
		
		# Gỡ an toàn bằng biến đã lưu
		goc.remove_child(choi_sheet)
		choi_sheet.queue_free()
		
		if tao_tap_scene and tao_tap_scene.has_method("choi_thu_doan_luyen_tap"):
			tao_tap_scene.call_deferred("choi_thu_doan_luyen_tap")
		return

	# Chế độ chơi bình thường từ Danh sách bài học
	var duong_dan_da_luu = choi_sheet.duong_dan_bai_hoc
	var la_luyen_tap = choi_sheet.phan_luyen_tap
	var kiem_tra_sai = choi_sheet.kiem_tra_bam_sai_phim

	var choi_sheet_scene = load("res://scene/phanchoi/ChoiSheet.tscn")
	var scene_moi = choi_sheet_scene.instantiate()

	scene_moi.duong_dan_bai_hoc = duong_dan_da_luu
	scene_moi.phan_luyen_tap = la_luyen_tap
	scene_moi.kiem_tra_bam_sai_phim = kiem_tra_sai

	# Gỡ an toàn bằng biến đã lưu
	goc.remove_child(choi_sheet)
	choi_sheet.queue_free()

	# Thêm Scene mới
	goc.add_child(scene_moi)
	cay_thu_muc.current_scene = scene_moi

func _on_ve_ds_button_down() -> void:
	if choi_sheet.che_do_choi_thu:
		choi_sheet.thoat_choi_thu()
	else:
		get_tree().change_scene_to_file("res://scene/menu/DanhSachBaiHoc.tscn")

func _on_quan_ly_sheet_bai_hat_ket_thuc() -> void:
	nen_tong_ket.show()
	if choi_sheet.che_do_choi_thu and ve_ds_btn:
		ve_ds_btn.text = tr("CHOISHEET_BACK_TO_CREATE")

	ten.text = quan_ly_sheet.get_ten_bai_hat()
	_dieu_chinh_co_chu_ten(ten.text)
	tac_gia.text = tr("CHOISHEET_AUTHOR_VALUE") % quan_ly_sheet.get_tac_gia()
	nguoi_tao.text = tr("CHOISHEET_CREATOR_VALUE") % quan_ly_sheet.get_nguoi_tao_sheet()

	var so_tot = choi_sheet.get_so_phim_tot()
	var so_kha = choi_sheet.get_so_phim_kha()
	var so_trat = choi_sheet.get_so_phim_truot()
	var so_sai = choi_sheet.get_so_phim_sai()
	var diem_moi = choi_sheet.get_diem()
	var ky_luc_cu = choi_sheet.lay_diem_cao_nhat_cu()

	tot.text = tr("CHOISHEET_GOOD_VALUE") % so_tot
	kha.text = tr("CHOISHEET_OK_VALUE") % so_kha
	trat.text = tr("CHOISHEET_MISSED_VALUE") % so_trat
	if sai:
		sai.text = tr("CHOISHEET_WRONG_VALUE") % so_sai
		sai.modulate = Color(1.0, 0.55, 0.55, 1.0) if so_sai > 0 else Color.WHITE

	diem_cu.text = tr("CHOISHEET_RECORD_SCORE_VALUE") % ky_luc_cu
	if diem_moi > ky_luc_cu:
		diem.text = tr("CHOISHEET_NEW_RECORD") % diem_moi
	else:
		diem.text = tr("CHOISHEET_TOTAL_SCORE_VALUE") % diem_moi

	var chinh_xac: float = choi_sheet.lay_ti_le_hoan_thanh()
	var hang: String = choi_sheet.lay_hang_hien_tai()

	do_chinh_xac.text = tr("CHOISHEET_COMPLETION_VALUE") % chinh_xac
	danh_gia.text = hang

	match hang:
		"S+":
			danh_gia.modulate = Color.GOLD
		"S":
			danh_gia.modulate = Color.YELLOW
		"A":
			danh_gia.modulate = Color.GREEN_YELLOW
		"B":
			danh_gia.modulate = Color.DEEP_SKY_BLUE
		"C":
			danh_gia.modulate = Color.ORANGE
		"D":
			danh_gia.modulate = Color.ORANGE_RED
		_:
			danh_gia.modulate = Color.GRAY

func _dieu_chinh_co_chu_ten(noi_dung: String) -> void:
	if ten == null or ten.label_settings == null:
		return
	var ls: LabelSettings = ten.label_settings.duplicate()
	var do_dai := noi_dung.length()
	if do_dai > 75:
		ls.font_size = 24
	elif do_dai > 48:
		ls.font_size = 28
	elif do_dai > 30:
		ls.font_size = 32
	else:
		ls.font_size = 36
	ten.label_settings = ls

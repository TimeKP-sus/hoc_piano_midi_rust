extends Panel

@onready var hoc_tim_not: HocTimNot = $"../.."

@onready var ten: Label = $ten
@onready var nguoi_tao: Label = $nguoi_tao
@onready var diem: Label = $diem
@onready var diem_cu: Label = $diem_cu
@onready var so_lan_dung: Label = $so_lan_dung
@onready var so_lan_sai: Label = $so_lan_sai
@onready var danh_gia: Label = $danh_gia
@onready var so_lan_doan: Label = $so_lan_doan
@onready var do_chinh_xac: Label = $do_chinh_xac
@onready var nen_tong_ket: Panel = $".."
@onready var ve_ds_btn: Button = $ve_ds

func _ready() -> void:
	# Ẩn panel tổng kết lúc mới vào game
	nen_tong_ket.hide()

func _on_ve_ds_button_down() -> void:
	if hoc_tim_not.che_do_choi_thu:
		hoc_tim_not.thoat_choi_thu()
	else:
		get_tree().change_scene_to_file("res://scene/menu/DanhSachBaiHoc.tscn")

func _on_choi_lai_button_down() -> void:
	if hoc_tim_not.che_do_choi_thu:
		nen_tong_ket.hide()
		hoc_tim_not.khoi_dong_bai_hoc()
		hoc_tim_not.cap_nhat_diem()
		return

	var cay_thu_muc = get_tree()
	var goc = cay_thu_muc.root
	var scene_hien_tai = cay_thu_muc.current_scene

	var duong_dan_da_luu = scene_hien_tai.duong_dan_bai_hoc

	var hoc_tim_not_scene = load("res://scene/phanchoi/HocTimNot.tscn")
	var scene_moi = hoc_tim_not_scene.instantiate()

	scene_moi.duong_dan_bai_hoc = duong_dan_da_luu

	# Ép gỡ Scene cũ ra khỏi cây ngay lập tức để ngắt MIDI cũ
	goc.remove_child(scene_hien_tai)
	scene_hien_tai.queue_free()

	# Thêm Scene mới vào để kết nối lại MIDI an toàn
	goc.add_child(scene_moi)
	cay_thu_muc.current_scene = scene_moi

func _on_hoc_tim_not_xong_het_bai() -> void:
	nen_tong_ket.show()
	if hoc_tim_not.che_do_choi_thu and ve_ds_btn:
		ve_ds_btn.text = tr("HOCTIM_BACK_TO_CREATE")

	# Lấy thông tin cơ bản
	ten.text = tr("HOCTIM_LESSON_VALUE") % str(hoc_tim_not.get_ten_bai_hoc())
	_dieu_chinh_co_chu_ten(ten.text)
	nguoi_tao.text = tr("HOCTIM_CREATOR_VALUE") % str(hoc_tim_not.get_nguoi_tao())

	# Lấy thống kê
	var dung = hoc_tim_not.get_so_lan_dung()
	var sai = hoc_tim_not.get_so_lan_sai()
	var doan = dung + sai # Tổng số lần đã đánh giá
	var diem_so = hoc_tim_not.get_diem()
	var ky_luc_cu = hoc_tim_not.get_diem_cu()

	so_lan_dung.text = tr("HOCTIM_CORRECT_VALUE") % dung
	so_lan_sai.text = tr("HOCTIM_INCORRECT_VALUE") % sai
	so_lan_doan.text = tr("HOCTIM_GUESS_VALUE") % doan

	# Hiển thị điểm và so sánh kỷ lục
	diem_cu.text = tr("HOCTIM_RECORD_SCORE_VALUE") % ky_luc_cu
	if diem_so > ky_luc_cu:
		diem.text = tr("HOCTIM_NEW_RECORD") % diem_so
	else:
		diem.text = tr("HOCTIM_TOTAL_SCORE_VALUE") % diem_so

	# Tính % chính xác
	var chinh_xac: float = 0.0
	if doan > 0:
		chinh_xac = (float(dung) / float(doan)) * 100.0
		
	do_chinh_xac.text = tr("HOCTIM_COMPLETION_VALUE") % chinh_xac

	# Hiển thị hạng (Grade) tương ứng với tỷ lệ chính xác
	if chinh_xac >= 100.0:
		danh_gia.text = "S+"
		danh_gia.modulate = Color.GOLD
	elif chinh_xac >= 95.0:
		danh_gia.text = "S"
		danh_gia.modulate = Color.YELLOW
	elif chinh_xac >= 90.0:
		danh_gia.text = "A"
		danh_gia.modulate = Color.GREEN_YELLOW
	elif chinh_xac >= 70.0:
		danh_gia.text = "B"
		danh_gia.modulate = Color.DEEP_SKY_BLUE
	elif chinh_xac >= 50.0:
		danh_gia.text = "C"
		danh_gia.modulate = Color.ORANGE
	elif chinh_xac >= 30.0:
		danh_gia.text = "D"
		danh_gia.modulate = Color.ORANGE_RED
	else:
		danh_gia.text = "F"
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

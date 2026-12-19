extends Panel

@onready var hoc_nghe_not: HocNgheNot = $"../.."
@onready var nen_tong_ket: Panel = $".."

@onready var ten: Label = $ten
@onready var nguoi_tao: Label = $nguoi_tao
@onready var diem: Label = $diem
@onready var diem_cu: Label = $diem_cu
@onready var so_lan_dung: Label = $so_lan_dung
@onready var so_lan_sai: Label = $so_lan_sai
@onready var so_lan_nghe_lai: Label = $so_lan_nghe_lai
@onready var so_lan_doan: Label = $so_lan_doan
@onready var danh_gia: Label = $danh_gia
@onready var do_chinh_xac: Label = $do_chinh_xac
@onready var ve_ds_btn: Button = $ve_ds

func _ready() -> void:
	# Ẩn panel tổng kết lúc mới vào game
	nen_tong_ket.hide()

func _on_ve_ds_button_down() -> void:
	if hoc_nghe_not.che_do_choi_thu:
		hoc_nghe_not.thoat_choi_thu()
	else:
		get_tree().change_scene_to_file("res://scene/menu/DanhSachBaiHoc.tscn")

func _on_choi_lai_button_down() -> void:
	if hoc_nghe_not.che_do_choi_thu:
		nen_tong_ket.hide()
		hoc_nghe_not.khoi_dong_bai_hoc()
		hoc_nghe_not.cap_nhat_diem()
		return

	var cay_thu_muc = get_tree()
	var goc = cay_thu_muc.root
	var scene_hien_tai = cay_thu_muc.current_scene

	var duong_dan_da_luu = scene_hien_tai.duong_dan_bai_hoc

	# Đảm bảo đường dẫn này trỏ đúng tới Scene luyện nghe của bạn
	var hoc_nghe_not_scene = load("res://scene/phanchoi/HocNgheNot.tscn")
	var scene_moi = hoc_nghe_not_scene.instantiate()

	scene_moi.duong_dan_bai_hoc = duong_dan_da_luu

	# Ép gỡ Scene cũ ra khỏi cây ngay lập tức để ngắt MIDI cũ
	goc.remove_child(scene_hien_tai)
	scene_hien_tai.queue_free()

	# Thêm Scene mới vào để kết nối lại MIDI an toàn
	goc.add_child(scene_moi)
	cay_thu_muc.current_scene = scene_moi

func _on_hoc_nghe_not_xong_het_bai() -> void:
	nen_tong_ket.show()
	if hoc_nghe_not.che_do_choi_thu and ve_ds_btn:
		ve_ds_btn.text = tr("HOCNGHE_BACK_TO_CREATE")

	ten.text = tr("HOCNGHE_LESSON_VALUE") % str(hoc_nghe_not.get_ten_bai_hoc())
	_dieu_chinh_co_chu_ten(ten.text)
	nguoi_tao.text = tr("HOCNGHE_CREATOR_VALUE") % str(hoc_nghe_not.get_nguoi_tao())

	# Lấy dữ liệu thống kê từ Node Rust
	var dung = hoc_nghe_not.get_so_lan_dung()
	var sai = hoc_nghe_not.get_so_lan_sai()
	var doan = hoc_nghe_not.get_so_lan_doan()
	var nghe_lai = hoc_nghe_not.get_so_lan_nghe()
	var diem_so = hoc_nghe_not.get_diem()
	var ky_luc_cu = hoc_nghe_not.get_diem_cu()


	so_lan_dung.text = tr("HOCNGHE_CORRECT_VALUE") % dung
	so_lan_sai.text = tr("HOCNGHE_INCORRECT_VALUE") % sai
	so_lan_doan.text = tr("HOCNGHE_GUESS_VALUE") % doan
	so_lan_nghe_lai.text = tr("HOCNGHE_LISTEN_VALUE") % nghe_lai
	diem.text = str(diem_so)

	diem_cu.text = tr("HOCNGHE_RECORD_SCORE_VALUE") % ky_luc_cu
	if diem_so > ky_luc_cu:
		diem.text = tr("HOCNGHE_NEW_RECORD") % diem_so
	else:
		diem.text = str(diem_so)

	var chinh_xac: float = 0.0
	if doan > 0:
		var trong_so_phat = 0.3
		chinh_xac = (float(dung) / float(doan + (nghe_lai * trong_so_phat))) * 100.0
		
	do_chinh_xac.text = "%.2f%%" % chinh_xac
	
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

extends Node
class_name GgDriver

const WEB_APP_URL := "https://script.google.com/macros/s/AKfycbyOUFwQJxQf9pOVEtmgJpQh_hJgu661aWstEshJxoxFDdVgIvhF4DFXEdtUyHZnsvyfjg/exec"

const GIOI_HAN_UPLOAD_BYTES := 25 * 1024 * 1024 # 25 MB (phù hợp giới hạn payload Apps Script)

signal tien_trinh_thay_doi(hien_tai: int, tong_so: int, ten_file: String)
signal dong_bo_hoan_tat(thanh_cong: bool, thong_bao: String)
signal co_loi(noi_dung_loi: String)
signal ket_noi_kiem_tra_xong(online: bool, thong_bao: String)
signal danh_sach_chuong_drive_xong(thanh_cong: bool, danh_sach: Array, thong_bao: String)

var _http: HTTPRequest
var _http_kiem_tra: HTTPRequest
var _dang_chay: bool = false
var _dang_kiem_tra_mang: bool = false

func _ready() -> void:
	_http = HTTPRequest.new()
	_http.use_threads = true
	add_child(_http)

	_http_kiem_tra = HTTPRequest.new()
	_http_kiem_tra.use_threads = true
	add_child(_http_kiem_tra)

	# Đảm bảo thư mục bai_hoc luôn tồn tại ngay trong thư mục game
	DirAccess.make_dir_recursive_absolute(lay_thu_muc_bai_hoc())

# ============================================================================
# HÀM LẤY ĐƯỜNG DẪN THƯ MỤC bai_hoc NGAY TRONG THƯ MỤC GAME
# ============================================================================
func lay_thu_muc_bai_hoc() -> String:
	if OS.has_feature("editor"):
		return ProjectSettings.globalize_path("res://bai_hoc")
	return OS.get_executable_path().get_base_dir().path_join("bai_hoc")

# Dùng hàm này ở các scene khác để lấy đường dẫn file trong bai_hoc
# Ví dụ: DriveSync.lay_duong_dan_file("choi_sheet/bridge_guard_theme_1795884598.json")
func lay_duong_dan_file(duong_dan_tuong_doi: String) -> String:
	var p := duong_dan_tuong_doi.replace("\\", "/")
	if p.begins_with("res://bai_hoc/"):
		p = p.substr("res://bai_hoc/".length())
	elif p.begins_with("bai_hoc/"):
		p = p.substr("bai_hoc/".length())
	return lay_thu_muc_bai_hoc().path_join(p)

# ============================================================================
# 1. TẢI TOÀN BỘ THƯ MỤC BÀI HỌC TỪ DRIVE VỀ THƯ MỤC GAME
# ============================================================================
func tai_ve_local(thu_muc_dich: String = "") -> void:
	if _dang_chay:
		push_warning("Đang có tiến trình đồng bộ khác đang chạy.")
		return
	_dang_chay = true

	if thu_muc_dich.is_empty():
		thu_muc_dich = lay_thu_muc_bai_hoc()

	_http.download_file = ""
	var url_quet := "%s?action=quet_cay" % WEB_APP_URL
	var err_req := _http.request(url_quet, [], HTTPClient.METHOD_GET)
	if err_req != OK:
		_ket_thuc(false, "Không gửi được yêu cầu quét thư mục Drive.")
		return

	var res: Array = await _http.request_completed
	var body_text: String = res[3].get_string_from_utf8()
	if res[0] != HTTPRequest.RESULT_SUCCESS or res[1] != 200:
		_ket_thuc(false, "Lỗi HTTP %d khi quét Google Drive: %s" % [res[1], _rut_gon_phan_hoi(body_text)])
		return

	var ket_qua_parse := _phan_tich_json_phan_hoi(body_text)
	if not ket_qua_parse["hop_le"]:
		_ket_thuc(false, "Phản hồi quét Drive không phải JSON (HTTP %d): %s" % [res[1], _rut_gon_phan_hoi(body_text)])
		return
	var parsed = ket_qua_parse["du_lieu"]

	if not (parsed is Dictionary and parsed.get("ok", false)):
		_ket_thuc(false, "Lỗi đọc dữ liệu từ Apps Script: " + body_text)
		return

	var du_lieu: Dictionary = parsed["duLieu"]
	var ds_thu_muc: Array = du_lieu.get("thuMuc", [])
	var ds_file: Array = du_lieu.get("files", [])

	DirAccess.make_dir_recursive_absolute(thu_muc_dich)
	for tm in ds_thu_muc:
		DirAccess.make_dir_recursive_absolute(thu_muc_dich.path_join(tm))

	var tong_so := ds_file.size()
	var co_file_loi := false
	for i in range(tong_so):
		var f: Dictionary = ds_file[i]
		var file_id: String = f["id"]
		var ten_file: String = f["ten"]
		var tm_con: String = f["duongDanThuMuc"]

		emit_signal("tien_trinh_thay_doi", i + 1, tong_so, ten_file)

		var thu_muc_luu := thu_muc_dich if tm_con.is_empty() else thu_muc_dich.path_join(tm_con)
		DirAccess.make_dir_recursive_absolute(thu_muc_luu)
		var path_local := thu_muc_luu.path_join(ten_file)

		var link_tai := _tao_link_tai_truc_tiep(file_id)
		_http.download_file = path_local
		var err_dl := _http.request(link_tai, [], HTTPClient.METHOD_GET)
		if err_dl != OK:
			emit_signal("co_loi", "Không thể bắt đầu tải: " + ten_file)
			co_file_loi = true
			continue

		var dl_res: Array = await _http.request_completed
		if dl_res[0] != HTTPRequest.RESULT_SUCCESS or dl_res[1] != 200:
			if FileAccess.file_exists(path_local):
				DirAccess.remove_absolute(path_local)
			emit_signal("co_loi", "Lỗi HTTP %d khi tải: %s" % [dl_res[1], ten_file])
			co_file_loi = true
			continue

		if _la_file_html_loi(path_local):
			DirAccess.remove_absolute(path_local)
			emit_signal("co_loi", "Bị chặn tải '%s'. Hãy kiểm tra quyền chia sẻ công khai của thư mục Drive!" % ten_file)
			co_file_loi = true

	_http.download_file = ""
	if co_file_loi:
		_ket_thuc(false, "Đã tải nhưng có file bị lỗi (%d file)." % tong_so)
	else:
		_ket_thuc(true, "Đã đồng bộ xong %d file về %s" % [tong_so, thu_muc_dich])

func lay_danh_sach_chuong_drive() -> void:
	if _dang_chay:
		emit_signal("danh_sach_chuong_drive_xong", false, [], "Đang có tiến trình đồng bộ khác.")
		return
	_dang_chay = true
	_http.download_file = ""

	var ket_qua_quet := await _quet_cay_drive()
	_dang_chay = false
	if not ket_qua_quet["thanh_cong"]:
		emit_signal("danh_sach_chuong_drive_xong", false, [], str(ket_qua_quet["thong_bao"]))
		return

	var files_theo_duong_dan: Dictionary = {}
	for file in ket_qua_quet["du_lieu"].get("files", []):
		if not (file is Dictionary):
			continue
		var duong_dan := _chuan_hoa_duong_dan_noi_bo(
			str(file.get("duongDanThuMuc", "")).path_join(str(file.get("ten", "")))
		)
		files_theo_duong_dan[duong_dan] = file

	var cac_duong_dan: Array[String] = []
	for duong_dan in files_theo_duong_dan:
		if str(duong_dan).begins_with("danh_sach/") and str(duong_dan).get_extension().to_lower() == "json":
			cac_duong_dan.append(str(duong_dan))
	cac_duong_dan.sort()

	var danh_sach: Array[Dictionary] = []
	for duong_dan in cac_duong_dan:
		var file: Dictionary = files_theo_duong_dan[duong_dan]
		danh_sach.append({
			"duong_dan": duong_dan,
			"ten_file": str(file["ten"])
		})
	emit_signal("danh_sach_chuong_drive_xong", true, danh_sach, "Đã đọc %d JSON chương từ Drive." % danh_sach.size())

func tai_ve_chuong(duong_dan_chuong: String) -> void:
	if _dang_chay:
		push_warning("Đang có tiến trình đồng bộ khác đang chạy.")
		return
	if not duong_dan_chuong.begins_with("danh_sach/") or duong_dan_chuong.get_extension().to_lower() != "json":
		_ket_thuc(false, "Đường dẫn JSON chương không hợp lệ.")
		return

	_dang_chay = true
	_http.download_file = ""
	var ket_qua_quet := await _quet_cay_drive()
	if not ket_qua_quet["thanh_cong"]:
		_ket_thuc(false, str(ket_qua_quet["thong_bao"]))
		return

	var files_theo_duong_dan: Dictionary = {}
	for file in ket_qua_quet["du_lieu"].get("files", []):
		if not (file is Dictionary):
			continue
		var duong_dan := _chuan_hoa_duong_dan_noi_bo(
			str(file.get("duongDanThuMuc", "")).path_join(str(file.get("ten", "")))
		)
		files_theo_duong_dan[duong_dan] = file

	var duong_dan_goc := _chuan_hoa_duong_dan_noi_bo(duong_dan_chuong)
	if not files_theo_duong_dan.has(duong_dan_goc):
		_ket_thuc(false, "Không tìm thấy JSON chương trên Drive: " + duong_dan_chuong)
		return

	var hang_doi: Array[String] = [duong_dan_goc]
	var files_da_chon: Dictionary = {}
	var noi_dung_json: Dictionary = {}
	var loi: Array[String] = []
	while not hang_doi.is_empty():
		var duong_dan: String = hang_doi.pop_front()
		if files_da_chon.has(duong_dan):
			continue

		var file: Dictionary = files_theo_duong_dan[duong_dan]
		files_da_chon[duong_dan] = file
		if str(file["ten"]).get_extension().to_lower() != "json":
			continue

		var ket_qua_doc := await _doc_file_drive(str(file["id"]))
		if not ket_qua_doc["thanh_cong"]:
			loi.append(str(ket_qua_doc["thong_bao"]))
			continue

		var bytes: PackedByteArray = ket_qua_doc["bytes"]
		var ket_qua_json := _phan_tich_json_phan_hoi(bytes.get_string_from_utf8())
		if not ket_qua_json["hop_le"] or ket_qua_json.get("du_lieu") == null:
			loi.append("JSON trên Drive không hợp lệ: " + duong_dan)
			continue

		noi_dung_json[duong_dan] = bytes
		var cac_tham_chieu: Array[String] = []
		_thu_thap_duong_dan_json(ket_qua_json["du_lieu"], cac_tham_chieu)
		for tham_chieu in cac_tham_chieu:
			var duong_dan_tham_chieu := _giai_duong_dan_tham_chieu(
				tham_chieu,
				str(file.get("duongDanThuMuc", "")),
				files_theo_duong_dan
			)
			if duong_dan_tham_chieu.is_empty():
				continue
			if not files_theo_duong_dan.has(duong_dan_tham_chieu):
				loi.append("Không tìm thấy file được JSON tham chiếu trên Drive: " + tham_chieu)
				continue
			if not files_da_chon.has(duong_dan_tham_chieu):
				hang_doi.append(duong_dan_tham_chieu)

	if not loi.is_empty():
		_ket_thuc(false, "Không thể tải chương: " + "; ".join(PackedStringArray(loi)))
		return

	var thu_muc_dich := lay_thu_muc_bai_hoc()
	var duong_dan_ds := files_da_chon.keys()
	duong_dan_ds.sort()
	var tong_so := duong_dan_ds.size()
	var co_file_loi := false
	for i in range(tong_so):
		var duong_dan: String = duong_dan_ds[i]
		var file: Dictionary = files_da_chon[duong_dan]
		var ten_file := str(file["ten"])
		emit_signal("tien_trinh_thay_doi", i + 1, tong_so, ten_file)

		var thu_muc_con := duong_dan.get_base_dir()
		var thu_muc_luu := thu_muc_dich if thu_muc_con == "." else thu_muc_dich.path_join(thu_muc_con)
		if DirAccess.make_dir_recursive_absolute(thu_muc_luu) != OK:
			emit_signal("co_loi", "Không tạo được thư mục lưu: " + thu_muc_luu)
			co_file_loi = true
			continue
		var path_local := thu_muc_luu.path_join(ten_file)

		if noi_dung_json.has(duong_dan):
			var file_local := FileAccess.open(path_local, FileAccess.WRITE)
			if file_local == null:
				emit_signal("co_loi", "Không thể ghi file: " + path_local)
				co_file_loi = true
				continue
			file_local.store_buffer(noi_dung_json[duong_dan])
			file_local.close()
			continue

		var link_tai := _tao_link_tai_truc_tiep(str(file["id"]))
		_http.download_file = path_local
		var err_dl := _http.request(link_tai, [], HTTPClient.METHOD_GET)
		if err_dl != OK:
			emit_signal("co_loi", "Không thể bắt đầu tải: " + ten_file)
			co_file_loi = true
			continue

		var dl_res: Array = await _http.request_completed
		if dl_res[0] != HTTPRequest.RESULT_SUCCESS or dl_res[1] != 200 or _la_file_html_loi(path_local):
			if FileAccess.file_exists(path_local):
				DirAccess.remove_absolute(path_local)
			emit_signal("co_loi", "Lỗi tải file '%s' (HTTP %d)." % [ten_file, dl_res[1]])
			co_file_loi = true

	_http.download_file = ""
	if co_file_loi:
		_ket_thuc(false, "Đã tải chương nhưng có file bị lỗi (%d file)." % tong_so)
	else:
		_ket_thuc(true, "Đã tải xong chương %s (%d file)." % [duong_dan_goc.get_file(), tong_so])

func _quet_cay_drive() -> Dictionary:
	var url_quet := "%s?action=quet_cay" % WEB_APP_URL
	var err := _http.request(url_quet, [], HTTPClient.METHOD_GET)
	if err != OK:
		return {"thanh_cong": false, "thong_bao": "Không gửi được yêu cầu quét Google Drive."}

	var res: Array = await _http.request_completed
	var body_text: String = res[3].get_string_from_utf8()
	if res[0] != HTTPRequest.RESULT_SUCCESS or res[1] != 200:
		return {
			"thanh_cong": false,
			"thong_bao": "Lỗi HTTP %d khi quét Drive: %s" % [res[1], _rut_gon_phan_hoi(body_text)]
		}

	var ket_qua_parse := _phan_tich_json_phan_hoi(body_text)
	if not ket_qua_parse["hop_le"]:
		return {"thanh_cong": false, "thong_bao": "Phản hồi quét Drive không phải JSON."}
	var data = ket_qua_parse["du_lieu"]
	if not (data is Dictionary and data.get("ok", false)):
		return {"thanh_cong": false, "thong_bao": "Không đọc được danh sách từ Google Drive."}
	return {"thanh_cong": true, "du_lieu": data["duLieu"]}

func _doc_file_drive(file_id: String) -> Dictionary:
	var link_tai := _tao_link_tai_truc_tiep(file_id)
	var err := _http.request(link_tai, [], HTTPClient.METHOD_GET)
	if err != OK:
		return {"thanh_cong": false, "thong_bao": "Không thể bắt đầu tải JSON Drive: " + file_id}

	var res: Array = await _http.request_completed
	if res[0] != HTTPRequest.RESULT_SUCCESS or res[1] != 200:
		return {"thanh_cong": false, "thong_bao": "Lỗi HTTP %d khi tải JSON Drive: %s" % [res[1], file_id]}
	if _la_bytes_html_loi(res[3]):
		return {
			"thanh_cong": false,
			"thong_bao": "Không thể tải JSON '%s'. Hãy kiểm tra quyền chia sẻ công khai của file Drive." % file_id
		}
	return {"thanh_cong": true, "bytes": res[3]}

func kiem_tra_mang() -> void:
	if _dang_kiem_tra_mang:
		return
	_dang_kiem_tra_mang = true

	var url_kiem_tra := "%s?action=doc_danh_sach" % WEB_APP_URL
	var err := _http_kiem_tra.request(url_kiem_tra, [], HTTPClient.METHOD_GET)
	if err != OK:
		_dang_kiem_tra_mang = false
		emit_signal("ket_noi_kiem_tra_xong", false, "Không gửi được yêu cầu kiểm tra mạng.")
		return

	var res: Array = await _http_kiem_tra.request_completed
	_dang_kiem_tra_mang = false
	var body_text: String = res[3].get_string_from_utf8()
	if res[0] != HTTPRequest.RESULT_SUCCESS or res[1] != 200:
		emit_signal("ket_noi_kiem_tra_xong", false, "Không kết nối được Drive (HTTP %d)." % res[1])
		return

	var ket_qua_parse := _phan_tich_json_phan_hoi(body_text)
	if not ket_qua_parse["hop_le"]:
		emit_signal("ket_noi_kiem_tra_xong", false, "Drive trả về phản hồi không hợp lệ.")
		return

	var data = ket_qua_parse["du_lieu"]
	if data is Dictionary and data.get("ok", false):
		emit_signal("ket_noi_kiem_tra_xong", true, "Kết nối Google Drive thành công.")
	else:
		emit_signal("ket_noi_kiem_tra_xong", false, "Không truy cập được API Google Drive.")

# ============================================================================
# 2. ĐẨY CÁC BÀI HỌC ĐƯỢC THAM CHIẾU TRONG bai_hoc/danh_sach LÊN DRIVE
# ============================================================================
func tai_len_drive(thu_muc_nguon: String = "", ds_chuong: Array[String] = []) -> void:
	if _dang_chay:
		push_warning("Đang có tiến trình đồng bộ khác đang chạy.")
		return
	_dang_chay = true
	if ds_chuong.is_empty():
		_ket_thuc(false, "Vui lòng chọn ít nhất một JSON trong danh_sach trước khi tải lên Drive.")
		return

	if thu_muc_nguon.is_empty():
		thu_muc_nguon = lay_thu_muc_bai_hoc()

	var ds_file: Array[Dictionary] = []
	_quet_file_local(thu_muc_nguon, "", ds_file)

	var ket_qua_chon := _chon_file_de_upload(ds_file, ds_chuong)
	var loi_chon: Array = ket_qua_chon["loi"]
	if not loi_chon.is_empty():
		_ket_thuc(false, "Không thể chuẩn bị danh sách upload: " + "; ".join(PackedStringArray(loi_chon)))
		return

	ds_file = ket_qua_chon["files"]
	var tong_so := ds_file.size()
	if tong_so == 0:
		_ket_thuc(false, "Không tìm thấy JSON bài học nào trong bai_hoc/danh_sach.")
		return

	_http.download_file = ""
	var co_file_loi := false

	for i in range(tong_so):
		var item := ds_file[i]
		var path_day_du: String = item["path_day_du"]
		var ten_file: String = item["ten_file"]
		var tm_con: String = item["thu_muc_con"]

		emit_signal("tien_trinh_thay_doi", i + 1, tong_so, ten_file)

		var bytes := FileAccess.get_file_as_bytes(path_day_du)
		if bytes.size() > GIOI_HAN_UPLOAD_BYTES:
			var gioi_han_mb: int = GIOI_HAN_UPLOAD_BYTES >> 20
			emit_signal("co_loi", "Bỏ qua file > %dMB (hãy kéo thả tay lên Drive): %s" % [gioi_han_mb, ten_file])
			co_file_loi = true
			continue

		var payload := {
			"action": "upload_file",
			"duongDanThuMuc": tm_con,
			"tenFile": ten_file,
			"loaiMime": _lay_mime_type(ten_file),
			"base64": Marshalls.raw_to_base64(bytes),
			"ghiDe": false
		}

		var data := await _gui_post_apps_script(payload)
		if not (data is Dictionary and data.get("ok", false)):
			emit_signal("co_loi", "Upload '%s' lỗi: %s" % [ten_file, str(data.get("loi", data))])
			co_file_loi = true

	if co_file_loi:
		_ket_thuc(false, "Upload hoàn tất nhưng có file bị lỗi (%d file được chọn)." % tong_so)
	else:
		_ket_thuc(true, "Đã tải lên Drive hoàn tất (%d file được chọn)." % tong_so)

# ============================================================================
# HÀM PHỤ TRỢ
# ============================================================================
func _ket_thuc(thanh_cong: bool, thong_bao: String) -> void:
	_dang_chay = false
	_http.download_file = ""
	emit_signal("dong_bo_hoan_tat", thanh_cong, thong_bao)

func _gui_post_apps_script(payload: Dictionary) -> Dictionary:
	var headers := PackedStringArray(["Content-Type: application/json"])
	_http.download_file = ""
	var max_redirects_cu := _http.max_redirects
	_http.max_redirects = 0

	var err := _http.request(WEB_APP_URL, headers, HTTPClient.METHOD_POST, JSON.stringify(payload))
	if err != OK:
		_http.max_redirects = max_redirects_cu
		return {"ok": false, "loi": "Lỗi khởi tạo request POST: %d" % err}

	var res: Array = await _http.request_completed
	_http.max_redirects = max_redirects_cu
	var result_code: int = res[0]
	var http_code: int = res[1]
	var response_headers: PackedStringArray = res[2]
	var body_text: String = res[3].get_string_from_utf8()
	var ma_chuyen_huong: Array[int] = [301, 302, 303, 307, 308]
	var la_chuyen_huong := ma_chuyen_huong.has(http_code)

	if result_code != HTTPRequest.RESULT_SUCCESS and not (
		result_code == HTTPRequest.RESULT_REDIRECT_LIMIT_REACHED and la_chuyen_huong
	):
		return {"ok": false, "loi": "Lỗi kết nối mạng (mã %d)." % result_code}

	if la_chuyen_huong:
		var redirect_url := ""
		for header in response_headers:
			if header.to_lower().begins_with("location:"):
				redirect_url = header.substr("location:".length()).strip_edges()
				break
		if redirect_url.is_empty():
			return {"ok": false, "loi": "Google không trả về header Location sau POST."}

		var err_get := _http.request(redirect_url, [], HTTPClient.METHOD_GET)
		if err_get != OK:
			return {"ok": false, "loi": "Lỗi lấy kết quả sau chuyển hướng: %d" % err_get}

		var get_res: Array = await _http.request_completed
		http_code = get_res[1]
		body_text = get_res[3].get_string_from_utf8()
		if get_res[0] != HTTPRequest.RESULT_SUCCESS:
			return {"ok": false, "loi": "Lỗi đọc phản hồi sau chuyển hướng (mã %d)." % get_res[0]}

	if http_code != 200:
		return {"ok": false, "loi": "HTTP %d: %s" % [http_code, _rut_gon_phan_hoi(body_text)]}

	var ket_qua_parse := _phan_tich_json_phan_hoi(body_text)
	if not ket_qua_parse["hop_le"] or not (ket_qua_parse.get("du_lieu") is Dictionary):
		return {"ok": false, "loi": "Phản hồi không phải JSON: " + _rut_gon_phan_hoi(body_text)}
	return ket_qua_parse["du_lieu"]

func _tao_link_tai_truc_tiep(file_id: String) -> String:
	return "https://drive.usercontent.google.com/download?id=%s&export=download&confirm=t" % file_id

func _phan_tich_json_phan_hoi(noi_dung: String) -> Dictionary:
	var json := JSON.new()
	var loi := json.parse(noi_dung)
	if loi != OK:
		return {"hop_le": false}
	return {"hop_le": true, "du_lieu": json.data}

func _rut_gon_phan_hoi(noi_dung: String) -> String:
	var noi_dung_da_cat := noi_dung.strip_edges()
	if noi_dung_da_cat.is_empty():
		return "(phản hồi rỗng)"
	return noi_dung_da_cat.left(300)

func _la_file_html_loi(path_local: String) -> bool:
	var f := FileAccess.open(path_local, FileAccess.READ)
	if not f or f.get_length() == 0:
		return false
	var dau := f.get_buffer(256).get_string_from_utf8().strip_edges().to_lower()
	f.close()
	return _la_chuoi_html_loi(dau)

func _la_bytes_html_loi(bytes: PackedByteArray) -> bool:
	var dau := bytes.slice(0, mini(bytes.size(), 256)).get_string_from_utf8().strip_edges().to_lower()
	return _la_chuoi_html_loi(dau)

func _la_chuoi_html_loi(noi_dung: String) -> bool:
	return noi_dung.begins_with("<!doctype") or noi_dung.begins_with("<html")

func _quet_file_local(goc: String, tuong_doi: String, ket_qua: Array[Dictionary]) -> void:
	var path_hien_tai := goc if tuong_doi.is_empty() else goc.path_join(tuong_doi)
	var dir := DirAccess.open(path_hien_tai)
	if not dir:
		return

	dir.list_dir_begin()
	var ten := dir.get_next()
	while ten != "":
		if ten != "." and ten != "..":
			var con := ten if tuong_doi.is_empty() else tuong_doi.path_join(ten)
			if dir.current_is_dir():
				_quet_file_local(goc, con, ket_qua)
			else:
				var ext := ten.get_extension().to_lower()
				if ext != "import" and ext != "uid":
					ket_qua.append({
						"path_day_du": path_hien_tai.path_join(ten),
						"ten_file": ten,
						"thu_muc_con": tuong_doi
					})
		ten = dir.get_next()
	dir.list_dir_end()

func lay_danh_sach_chuong_local(thu_muc_nguon: String = "") -> Array[Dictionary]:
	if thu_muc_nguon.is_empty():
		thu_muc_nguon = lay_thu_muc_bai_hoc()

	var ds_file: Array[Dictionary] = []
	_quet_file_local(thu_muc_nguon, "", ds_file)
	var danh_sach: Array[Dictionary] = []
	var files_theo_duong_dan: Dictionary = {}
	var cac_duong_dan: Array[String] = []
	for item in ds_file:
		var duong_dan := _chuan_hoa_duong_dan_noi_bo(
			str(item["thu_muc_con"]).path_join(str(item["ten_file"]))
		)
		if duong_dan.begins_with("danh_sach/") and str(item["ten_file"]).get_extension().to_lower() == "json":
			files_theo_duong_dan[duong_dan] = item
			cac_duong_dan.append(duong_dan)
	cac_duong_dan.sort()
	for duong_dan in cac_duong_dan:
		danh_sach.append({
			"duong_dan": duong_dan,
			"ten_file": str(files_theo_duong_dan[duong_dan]["ten_file"])
		})
	return danh_sach

func _chon_file_de_upload(ds_file: Array[Dictionary], ds_chuong: Array[String] = []) -> Dictionary:
	var files_theo_duong_dan: Dictionary = {}
	for item in ds_file:
		var duong_dan := _chuan_hoa_duong_dan_noi_bo(str(item["thu_muc_con"]).path_join(str(item["ten_file"])))
		files_theo_duong_dan[duong_dan] = item

	var hang_doi: Array[String] = []
	var loi: Array[String] = []
	for duong_dan_chuong in ds_chuong:
		var duong_dan_chuan := _chuan_hoa_duong_dan_noi_bo(duong_dan_chuong)
		if not duong_dan_chuan.begins_with("danh_sach/") or duong_dan_chuan.get_extension().to_lower() != "json":
			loi.append("Đường dẫn JSON chương không hợp lệ: " + duong_dan_chuong)
		elif not files_theo_duong_dan.has(duong_dan_chuan):
			loi.append("Không tìm thấy JSON chương cục bộ: " + duong_dan_chuan)
		elif not hang_doi.has(duong_dan_chuan):
			hang_doi.append(duong_dan_chuan)
	if not loi.is_empty():
		return {"files": [], "loi": loi}
	if hang_doi.is_empty():
		return {"files": [], "loi": ["Không tìm thấy JSON nào trong bai_hoc/danh_sach."]}
	var files_da_chon: Dictionary = {}
	while not hang_doi.is_empty():
		var duong_dan: String = hang_doi.pop_front()
		if files_da_chon.has(duong_dan):
			continue

		var item: Dictionary = files_theo_duong_dan[duong_dan]
		files_da_chon[duong_dan] = item
		if str(item["ten_file"]).get_extension().to_lower() != "json":
			continue

		var file_json := FileAccess.open(str(item["path_day_du"]), FileAccess.READ)
		if file_json == null:
			loi.append("Không đọc được JSON: " + duong_dan)
			continue
		var ket_qua_json := _phan_tich_json_phan_hoi(file_json.get_as_text())
		file_json.close()
		if not ket_qua_json["hop_le"] or ket_qua_json.get("du_lieu") == null:
			loi.append("JSON không hợp lệ: " + duong_dan)
			continue
		var du_lieu = ket_qua_json["du_lieu"]

		var cac_tham_chieu: Array[String] = []
		_thu_thap_duong_dan_json(du_lieu, cac_tham_chieu)
		for tham_chieu in cac_tham_chieu:
			var duong_dan_tham_chieu := _giai_duong_dan_tham_chieu(tham_chieu, str(item["thu_muc_con"]), files_theo_duong_dan)
			if duong_dan_tham_chieu.is_empty():
				continue
			if not files_theo_duong_dan.has(duong_dan_tham_chieu):
				loi.append("Không tìm thấy file được JSON tham chiếu: " + tham_chieu)
				continue
			if not files_da_chon.has(duong_dan_tham_chieu):
				hang_doi.append(duong_dan_tham_chieu)

	var ket_qua: Array[Dictionary] = []
	var ds_file_chuong: Array[Dictionary] = []
	var cac_duong_dan := files_da_chon.keys()
	cac_duong_dan.sort()
	for duong_dan in cac_duong_dan:
		var file_da_chon: Dictionary = files_da_chon[duong_dan]
		if str(duong_dan).begins_with("danh_sach/"):
			ds_file_chuong.append(file_da_chon)
		else:
			ket_qua.append(file_da_chon)
	ket_qua.append_array(ds_file_chuong)
	return {"files": ket_qua, "loi": loi}

func _thu_thap_duong_dan_json(du_lieu: Variant, ket_qua: Array[String]) -> void:
	if du_lieu is Dictionary:
		for khoa in du_lieu:
			var gia_tri = du_lieu[khoa]
			if str(khoa).begins_with("duong_dan") and gia_tri is String and not gia_tri.strip_edges().is_empty():
				ket_qua.append(gia_tri.strip_edges())
			_thu_thap_duong_dan_json(gia_tri, ket_qua)
	elif du_lieu is Array:
		for gia_tri in du_lieu:
			_thu_thap_duong_dan_json(gia_tri, ket_qua)

func _giai_duong_dan_tham_chieu(tham_chieu: String, thu_muc_json: String, files_theo_duong_dan: Dictionary) -> String:
	var duong_dan := tham_chieu.replace("\\", "/").strip_edges()
	if duong_dan.begins_with("res://bai_hoc/"):
		duong_dan = duong_dan.substr("res://bai_hoc/".length())
	elif duong_dan.begins_with("bai_hoc/"):
		duong_dan = duong_dan.substr("bai_hoc/".length())
	elif duong_dan.begins_with("res://") or duong_dan.contains("://") or duong_dan.is_absolute_path():
		return ""

	var duong_dan_chuan := _chuan_hoa_duong_dan_noi_bo(duong_dan)
	if files_theo_duong_dan.has(duong_dan_chuan):
		return duong_dan_chuan

	var tuong_doi_json := _chuan_hoa_duong_dan_noi_bo(thu_muc_json.path_join(duong_dan))
	if files_theo_duong_dan.has(tuong_doi_json):
		return tuong_doi_json
	return duong_dan_chuan

func _chuan_hoa_duong_dan_noi_bo(duong_dan: String) -> String:
	var cac_phan: Array[String] = []
	for phan in duong_dan.replace("\\", "/").split("/"):
		if phan.is_empty() or phan == ".":
			continue
		if phan == "..":
			if cac_phan.is_empty():
				return ""
			cac_phan.pop_back()
		else:
			cac_phan.append(phan)
	return "/".join(cac_phan)

func _lay_mime_type(ten_file: String) -> String:
	match ten_file.get_extension().to_lower():
		"json": return "application/json"
		"mp3": return "audio/mpeg"
		"ogg": return "audio/ogg"
		"wav": return "audio/wav"
		"mp4": return "video/mp4"
		_: return "application/octet-stream"

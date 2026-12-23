use std::time::SystemTime;

use godot::classes::file_dialog::Access;
use godot::{
    builtin::{ Callable, GString, PackedStringArray }, classes::{
        Button,
        Control,
        DirAccess,
        FileDialog,
        IControl,
        InputEvent,
        InputEventKey,
        ItemList,
        LineEdit,
        ProjectSettings,
        SpinBox,
        TranslationServer,
    }, global::{ Error, Key, godot_print }, meta::ToGodot, obj::{ Base, Gd, WithBaseField }, prelude::{ GodotClass, godot_api },
};

use crate::{
    doc_sheet_json::{ BaiHocVideoJson, MocThoiGianJson, doc_file_video_json, luu_file_video_json },
    ham_phu::lay_duong_dan_goc,
    thong_bao,
};

fn chuan_hoa_ten_file(ten: &str) -> String {
    let mut kq = String::new();
    for c in ten.trim().chars() {
        if c.is_ascii_alphanumeric() {
            kq.push(c.to_ascii_lowercase());
        } else if c == ' ' || c == '_' || c == '-' {
            if !kq.ends_with('_') {
                kq.push('_');
            }
        }
    }
    kq.trim_matches('_').to_string()
}

#[derive(GodotClass)]
#[class(base = Control)]
pub struct TaoVideo {
    #[base]
    base: Base<Control>,

    ten_bai_hoc: GString,
    nguoi_tao: GString,
    duong_dan_video: GString,

    /// Bật/tắt chế độ Sửa trực tiếp mục đang chọn (false = Chế độ Thêm mới, true = Chế độ Sửa)
    che_do_sua: bool,
    vi_tri_dang_sua: i32,

    cac_moc: Vec<MocThoiGianJson>,
    bai_hoc_mo: Option<String>,
}

#[godot_api]
impl TaoVideo {
    fn hien_thong_bao(&self, noi_dung: &str, loai: &str) {
        if let Some(mut tb) = self.base().try_get_node_as::<thong_bao::ThongBao>("ThongBao") {
            let noi_dung = GString::from(noi_dung);
            match loai {
                "loi" => tb.bind_mut().thong_bao_loi(noi_dung),
                "canh_bao" => tb.bind_mut().thong_bao_canh_bao(noi_dung),
                "thong_tin" => tb.bind_mut().thong_bao_thong_tin(noi_dung),
                _ => tb.bind_mut().thong_bao_thanh_cong(noi_dung),
            }
        }
    }

    // ==================== GETTERS & SETTERS ====================
    #[func]
    pub fn set_ten_bai_hoc(&mut self, ten: GString) {
        self.ten_bai_hoc = ten.clone();
        if
            let Some(mut input) = self
                .base_mut()
                .try_get_node_as::<LineEdit>("KhungChinh/VBox/HangTen/TenBai_Input")
        {
            input.set_text(&ten);
        }
    }

    #[func]
    pub fn get_ten_bai_hoc(&self) -> GString {
        if
            let Some(input) = self
                .base()
                .try_get_node_as::<LineEdit>("KhungChinh/VBox/HangTen/TenBai_Input")
        {
            return input.get_text();
        }
        self.ten_bai_hoc.clone()
    }

    #[func]
    pub fn set_nguoi_tao(&mut self, nguoi: GString) {
        self.nguoi_tao = nguoi.clone();
        if
            let Some(mut input) = self
                .base_mut()
                .try_get_node_as::<LineEdit>("KhungChinh/VBox/HangTen/NguoiTao_Input")
        {
            input.set_text(&nguoi);
        }
    }

    #[func]
    pub fn get_nguoi_tao(&self) -> GString {
        if
            let Some(input) = self
                .base()
                .try_get_node_as::<LineEdit>("KhungChinh/VBox/HangTen/NguoiTao_Input")
        {
            return input.get_text();
        }
        self.nguoi_tao.clone()
    }

    #[func]
    pub fn set_duong_dan_video(&mut self, path: GString) {
        self.duong_dan_video = path.clone();
        if
            let Some(mut input) = self
                .base_mut()
                .try_get_node_as::<LineEdit>("KhungChinh/VBox/HangVideo/DuongDanVideo_Input")
        {
            input.set_text(&path);
        }
    }

    #[func]
    pub fn get_duong_dan_video(&self) -> GString {
        if
            let Some(input) = self
                .base()
                .try_get_node_as::<LineEdit>("KhungChinh/VBox/HangVideo/DuongDanVideo_Input")
        {
            return input.get_text();
        }
        self.duong_dan_video.clone()
    }

    // ==================== CHẾ ĐỘ BẬT/TẮT THÊM HOẶC SỬA ====================
    #[func]
    pub fn set_che_do_sua(&mut self, bat: bool) {
        self.che_do_sua = bat;
        if !bat {
            self.vi_tri_dang_sua = -1;
        }
        self.cap_nhat_nhan_nut_che_do();
    }

    #[func]
    pub fn get_che_do_sua(&self) -> bool {
        self.che_do_sua
    }

    #[func]
    pub fn dao_che_do_sua(&mut self) {
        let moi = !self.che_do_sua;
        self.set_che_do_sua(moi);
    }

    fn cap_nhat_nhan_nut_che_do(&mut self) {
        let dang_sua = self.che_do_sua && self.vi_tri_dang_sua >= 0;
        if
            let Some(mut btn) = self
                .base_mut()
                .try_get_node_as::<Button>("KhungChinh/VBox/HangThemMoc/ThemMoc_Btn")
        {
            if dang_sua {
                btn.set_text(&TranslationServer::singleton().translate("TAOVIDEO_SAVE_MARKER_EDIT").to_string());
            } else {
                btn.set_text(&TranslationServer::singleton().translate("TAOVIDEO_ADD_MARKER").to_string());
            }
        }
    }

    // ==================== LẤY THÔNG TIN CƠ BẢN ====================
    #[func]
    pub fn lay_so_luong_moc(&self) -> i32 {
        self.cac_moc.len() as i32
    }

    #[func]
    pub fn kiem_tra_hop_le(&self) -> bool {
        !self.get_ten_bai_hoc().to_string().trim().is_empty() &&
            !self.get_duong_dan_video().to_string().trim().is_empty()
    }

    #[func]
    pub fn lay_thong_tin_co_ban(&self) -> GString {
        GString::from(
            format!(
                "Bài Video: {} | Tác giả: {} | Số mốc: {} | Chế độ: {}",
                self.get_ten_bai_hoc(),
                self.get_nguoi_tao(),
                self.cac_moc.len(),
                if self.che_do_sua {
                    "SỬA"
                } else {
                    "THÊM"
                }
            )
        )
    }

    // ==================== THÊM / SỬA / XÓA MỐC THỜI GIAN ====================
    #[func]
    pub fn them_hoac_sua_moc(&mut self, thoi_gian: i32, tieu_de: GString) {
        let thoi_gian = thoi_gian.max(0);
        let td = tieu_de.to_string().trim().to_string();
        if td.is_empty() {
            self.hien_thong_bao(
                &TranslationServer::singleton()
                    .translate("TAOVIDEO_MARKER_TITLE_REQUIRED")
                    .to_string(),
                "canh_bao",
            );
            return;
        }

        if
            self.che_do_sua &&
            self.vi_tri_dang_sua >= 0 &&
            (self.vi_tri_dang_sua as usize) < self.cac_moc.len()
        {
            let idx = self.vi_tri_dang_sua as usize;
            self.cac_moc[idx].thoi_gian = thoi_gian;
            self.cac_moc[idx].tieu_de = td;
            self.set_che_do_sua(false);
        } else if let Some(moc) = self.cac_moc.iter_mut().find(|m| m.thoi_gian == thoi_gian) {
            moc.tieu_de = td;
        } else {
            self.cac_moc.push(MocThoiGianJson {
                thoi_gian,
                tieu_de: td,
            });
        }
        self.cap_nhat_ui_danh_sach_moc();
    }

    #[func]
    pub fn xoa_moc_tai(&mut self, vi_tri: i32) {
        if vi_tri >= 0 && (vi_tri as usize) < self.cac_moc.len() {
            self.cac_moc.remove(vi_tri as usize);
            self.set_che_do_sua(false);
            self.cap_nhat_ui_danh_sach_moc();
        }
    }

    #[func]
    pub fn cap_nhat_ui_danh_sach_moc(&mut self) {
        self.cac_moc.sort_by_key(|m| m.thoi_gian);
        let cac_moc = self.cac_moc.clone();
        if
            let Some(mut list) = self
                .base_mut()
                .try_get_node_as::<ItemList>("KhungChinh/VBox/DanhSachMoc")
        {
            list.clear();
            for m in &cac_moc {
                let template = TranslationServer::singleton().translate("TAOVIDEO_MARKER_ENTRY").to_string();
                let hien_thi = template
                    .replacen("%s", &m.thoi_gian.to_string(), 1)
                    .replacen("%s", &m.tieu_de, 1);
                list.add_item(&hien_thi);
            }
        }
    }

    // ==================== CALLBACKS TỪ GIAO DIỆN ====================
    #[func]
    fn _khi_bam_them_moc(&mut self) {
        let tg = self
            .base()
            .try_get_node_as::<SpinBox>("KhungChinh/VBox/HangThemMoc/ThoiGian_Spin")
            .map(|s| s.get_value() as i32)
            .unwrap_or(0);
        let td = self
            .base()
            .try_get_node_as::<LineEdit>("KhungChinh/VBox/HangThemMoc/TieuDeMoc_Input")
            .map(|l| l.get_text())
            .unwrap_or_default();

        self.them_hoac_sua_moc(tg, td);

        if
            let Some(mut l) = self
                .base_mut()
                .try_get_node_as::<LineEdit>("KhungChinh/VBox/HangThemMoc/TieuDeMoc_Input")
        {
            l.set_text("");
        }
    }

    #[func]
    fn _khi_chon_moc_trong_list(&mut self, idx: i64) {
        let i = idx as usize;
        if i < self.cac_moc.len() {
            let tg = self.cac_moc[i].thoi_gian;
            let td = self.cac_moc[i].tieu_de.clone();
            self.vi_tri_dang_sua = idx as i32;
            self.che_do_sua = true;
            self.cap_nhat_nhan_nut_che_do();

            if
                let Some(mut spin) = self
                    .base_mut()
                    .try_get_node_as::<SpinBox>("KhungChinh/VBox/HangThemMoc/ThoiGian_Spin")
            {
                spin.set_value(tg as f64);
            }
            if
                let Some(mut input) = self
                    .base_mut()
                    .try_get_node_as::<LineEdit>("KhungChinh/VBox/HangThemMoc/TieuDeMoc_Input")
            {
                input.set_text(&td);
            }
        }
    }
    #[func]
    pub fn khi_keo_tha_file(&mut self, danh_sach_file: PackedStringArray) {
        if danh_sach_file.is_empty() {
            return;
        }

        if let Some(duong_dan) = danh_sach_file.get(0) {
            let duong_dan_str: String = duong_dan.to_string().to_lowercase();
            if
                duong_dan_str.ends_with(".mp4") ||
                duong_dan_str.ends_with(".ogv") ||
                duong_dan_str.ends_with(".webm")
            {
                godot_print!("Đã kéo thả file Video: {}", duong_dan);
                self.hien_thong_bao(
                    &TranslationServer::singleton().translate("TAOVIDEO_FILE_SELECTED").to_string(),
                    "thanh_cong",
                );
                self.set_duong_dan_video(duong_dan.clone());
                self.base_mut().call("load_va_phat_video", &[duong_dan.to_variant()]);
            } else if
                // Xử lý nếu file kéo vào là file JSON bài học
                duong_dan_str.ends_with(".json")
            {
                godot_print!("Đã kéo thả file JSON bài học video: {}", duong_dan);
                self.hien_thong_bao(
                    &TranslationServer::singleton().translate("TAOVIDEO_OPENING_JSON").to_string(),
                    "thong_tin",
                );
                self.mo_bai_hoc_json(duong_dan);
            } else {
                godot_print!(
                    "Định dạng file không hỗ trợ! Vui lòng thả file Video (.mp4) hoặc JSON (.json)."
                );
                self.hien_thong_bao(
                    &TranslationServer::singleton().translate("TAOVIDEO_UNSUPPORTED_FILE").to_string(),
                    "canh_bao"
                );
            }
        }
    }

    #[func]
    fn _khi_bam_xoa_moc(&mut self) {
        let chon = self
            .base()
            .try_get_node_as::<ItemList>("KhungChinh/VBox/DanhSachMoc")
            .map(|mut l| l.get_selected_items())
            .unwrap_or_default();
        if !chon.is_empty() {
            if let Some(idx) = chon.get(0) {
                self.xoa_moc_tai(idx);
            }
        }
    }

    #[func]
    fn _khi_chon_file_video(&mut self, path: GString) {
        self.set_duong_dan_video(path.clone());
        self.base_mut().call("load_va_phat_video", &[path.to_variant()]);
    }

    #[func]
    pub fn luu_bai_hoc_json(&mut self, path: GString) -> bool {
        let ps = ProjectSettings::singleton();
        let duong_dan_goc: String = self.get_duong_dan_video().to_string().trim().to_string();

        if duong_dan_goc.is_empty() {
            self.hien_thong_bao(
                &TranslationServer::singleton().translate("TAOVIDEO_SELECT_VIDEO_FIRST").to_string(),
                "canh_bao",
            );
            return false;
        }

        let thu_muc_video_goc = format!("{}bai_hoc/video", lay_duong_dan_goc());
        let thu_muc_video_abs = ps
            .globalize_path(&GString::from(&thu_muc_video_goc))
            .to_string()
            .replace('\\', "/");
        let _ = DirAccess::make_dir_recursive_absolute(&GString::from(&thu_muc_video_abs));

        let duong_dan_goc_norm = duong_dan_goc.replace('\\', "/");
        if duong_dan_goc_norm.starts_with("bai_hoc/video/")
            || duong_dan_goc_norm.starts_with("res://bai_hoc/video/")
        {
            let duong_dan_chuan = duong_dan_goc_norm.trim_start_matches("res://");
            return self.thuc_hien_luu_json(path, GString::from(duong_dan_chuan));
        }

        // Kiểm tra nếu đường dẫn tuyệt đối đã nằm sẵn trong thư mục `bai_hoc/video/` -> Tránh nhân bản file
        let nguon_abs_str = ps
            .globalize_path(&GString::from(&duong_dan_goc_norm))
            .to_string()
            .replace('\\', "/");
        let thu_muc_prefix = format!("{}/", thu_muc_video_abs.trim_end_matches('/'));
        if nguon_abs_str
            .to_lowercase()
            .starts_with(&thu_muc_prefix.to_lowercase())
        {
            let phan_tuong_doi = &nguon_abs_str[thu_muc_prefix.len()..];
            if !phan_tuong_doi.is_empty() {
                let duong_dan_chuan = format!("bai_hoc/video/{}", phan_tuong_doi);
                self.set_duong_dan_video(GString::from(&duong_dan_chuan));
                return self.thuc_hien_luu_json(path, GString::from(&duong_dan_chuan));
            }
        }

        self.hien_thong_bao(
            &TranslationServer::singleton().translate("TAOVIDEO_COPYING_VIDEO").to_string(),
            "thong_tin",
        );

        let id_ngau_nhien: u64 = SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        let duoi_file = duong_dan_goc.rsplit('.').next().unwrap_or("mp4").to_lowercase();
        let ten_bai = chuan_hoa_ten_file(&self.get_ten_bai_hoc().to_string());

        let ten_file = if ten_bai.is_empty() {
            format!("video_{}.{}", id_ngau_nhien, duoi_file)
        } else {
            format!("{}_{}.{}", ten_bai, id_ngau_nhien, duoi_file)
        };

        let nguon_abs = ps.globalize_path(&GString::from(&duong_dan_goc));
        let dich_abs = GString::from(format!(
            "{}/{}",
            thu_muc_video_abs.trim_end_matches(&['/', '\\'][..]),
            ten_file
        ));
        let duong_dan_luu_json = format!("bai_hoc/video/{}", ten_file);
        let err: Error = DirAccess::copy_absolute(&nguon_abs, &dich_abs);

        if err == Error::OK {
            self.set_duong_dan_video(GString::from(&duong_dan_luu_json));
            self.thuc_hien_luu_json(path, GString::from(&duong_dan_luu_json))
        } else {
            godot_print!(
                "Lỗi copy video từ '{}' sang '{}': {:?}",
                nguon_abs,
                dich_abs,
                err
            );
            self.hien_thong_bao(
                &TranslationServer::singleton().translate("TAOVIDEO_COPY_ERROR").to_string(),
                "loi"
            );
            false
        }
    }

    /// Hàm lưu file JSON cuối cùng (Được dùng chung)
    fn thuc_hien_luu_json(
        &mut self,
        path_json: GString,
        duong_dan_video_chinh_thuc: GString
    ) -> bool {
        let data = BaiHocVideoJson {
            ten_bai_hoc: self.get_ten_bai_hoc().to_string().trim().to_string(),
            nguoi_tao: self.get_nguoi_tao().to_string().trim().to_string(),
            duong_dan_video: duong_dan_video_chinh_thuc.to_string(),
            cac_moc_thoi_gian: self.cac_moc.clone(),
        };

        let path_str = path_json.to_string();
        let ket_qua = luu_file_video_json(&path_str, &data);
        if ket_qua {
            self.bai_hoc_mo = Some(path_str);
        }
        let thong_bao = if ket_qua {
            TranslationServer::singleton().translate("TAOVIDEO_SAVE_SUCCESS").to_string()
        } else {
            TranslationServer::singleton().translate("TAOVIDEO_SAVE_ERROR").to_string()
        };
        self.hien_thong_bao(
            &thong_bao,
            if ket_qua {
                "thanh_cong"
            } else {
                "loi"
            }
        );
        ket_qua
    }

    #[func]
    pub fn get_bai_hoc_mo(&self) -> GString {
        GString::from(self.bai_hoc_mo.as_deref().unwrap_or(""))
    }

    #[func]
    pub fn dat_lai_bai_hoc_mo(&mut self) {
        self.bai_hoc_mo = None;
    }

    #[func]
    pub fn mo_bai_hoc_json(&mut self, path: GString) -> bool {
        let path_str = path.to_string();
        if let Some(data) = doc_file_video_json(&path_str) {
            self.bai_hoc_mo = Some(path_str);
            self.set_ten_bai_hoc(GString::from(&data.ten_bai_hoc));
            self.set_nguoi_tao(GString::from(&data.nguoi_tao));

            let path_video: GString = GString::from(&data.duong_dan_video);
            self.set_duong_dan_video(path_video.clone());

            self.cac_moc = data.cac_moc_thoi_gian;
            self.set_che_do_sua(false);
            self.cap_nhat_ui_danh_sach_moc();

            self.base_mut().call("load_va_phat_video", &[path_video.to_variant()]);
            godot_print!("Đã mở bài học từ file JSON: {}", path);
            self.hien_thong_bao(
                &TranslationServer::singleton().translate("TAOVIDEO_OPEN_SUCCESS").to_string(),
                "thanh_cong",
            );
            return true;
        }
        self.hien_thong_bao(
            &TranslationServer::singleton().translate("TAOVIDEO_OPEN_ERROR").to_string(),
            "loi",
        );
        false
    }

    #[func]
    fn _mo_popup_video(&mut self) {
        if let Some(mut d) = self.base_mut().try_get_node_as::<FileDialog>("HopThoaiChonVideo") {
            d.popup_centered();
        }
    }
    #[func]
    pub fn luu_thanh_file_moi(&mut self) {
        let id_ngau_nhien = SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        let ten_bai = chuan_hoa_ten_file(&self.get_ten_bai_hoc().to_string());

        let ten_file_moi: String = if ten_bai.is_empty() {
            format!("video_{}.json", id_ngau_nhien)
        } else {
            format!("{}_{}.json", ten_bai, id_ngau_nhien)
        };

        if let Some(mut d) = self.base_mut().try_get_node_as::<FileDialog>("HopThoaiLuuJson") {
            d.set_access(Access::FILESYSTEM);
            let thu_muc_json = format!("{}bai_hoc/xem_video", lay_duong_dan_goc());
            let thu_muc_abs = ProjectSettings::singleton()
                .globalize_path(&GString::from(&thu_muc_json));
            let _ = DirAccess::make_dir_recursive_absolute(&thu_muc_abs);
            d.set_current_dir(&thu_muc_abs);
            d.set_current_file(&GString::from(&ten_file_moi));
            d.popup_centered();
        }
    }

    #[func]
    fn _mo_popup_luu(&mut self) {
        if let Some(duong_dan_cu) = self.bai_hoc_mo.clone().filter(|p| !p.trim().is_empty()) {
            if let Some(mut d) = self.base_mut().try_get_node_as::<FileDialog>("HopThoaiLuuJson") {
                d.set_access(Access::FILESYSTEM);
                let duong_dan_abs = ProjectSettings::singleton()
                    .globalize_path(&GString::from(&duong_dan_cu))
                    .to_string()
                    .replace('\\', "/");
                if let Some((thu_muc, ten_file)) = duong_dan_abs.rsplit_once('/') {
                    if !thu_muc.is_empty() {
                        d.set_current_dir(&GString::from(thu_muc));
                    }
                    d.set_current_file(&GString::from(ten_file));
                } else {
                    d.set_current_file(&GString::from(&duong_dan_abs));
                }
                d.popup_centered();
                return;
            }
        }
        self.luu_thanh_file_moi();
    }

    #[func]
    fn _mo_popup_mo(&mut self) {
        let chu_so_huu = self.to_gd().upcast::<Control>();
        let mut dialog = crate::hop_thoai_chon_json::lay_hoac_tao_hop_thoai_chon_json(
            &mut *self.base_mut(),
            &chu_so_huu,
            "_khi_chon_json_tu_hop_thoai",
            "_khi_duyet_tep_ngoai",
        );
        dialog
            .bind_mut()
            .mo_chon(GString::from("xem_video"), GString::from("mo_video"));
    }

    #[func]
    fn _khi_chon_json_tu_hop_thoai(&mut self, duong_dan: GString, _muc_dich: GString) {
        let _ = self.mo_bai_hoc_json(duong_dan);
    }

    #[func]
    fn _khi_duyet_tep_ngoai(&mut self, _muc_dich: GString) {
        if let Some(mut d) = self.base_mut().try_get_node_as::<FileDialog>("HopThoaiMoJson") {
            d.set_access(Access::FILESYSTEM);
            let thu_muc_json = format!("{}bai_hoc/xem_video", lay_duong_dan_goc());
            let thu_muc_abs = ProjectSettings::singleton()
                .globalize_path(&GString::from(&thu_muc_json));
            let _ = DirAccess::make_dir_recursive_absolute(&thu_muc_abs);
            d.set_current_dir(&thu_muc_abs);
            d.popup_centered();
        }
    }

    #[func]
    fn _ve_menu_chinh(&mut self) {
        if let Some(mut tree) = self.base().get_tree() {
            tree.change_scene_to_file("res://scene/menu/MenuChinh.tscn");
        }
    }
}

#[godot_api]
impl IControl for TaoVideo {
    fn init(base: Base<Control>) -> Self {
        Self {
            base,
            ten_bai_hoc: GString::new(),
            nguoi_tao: GString::from("timekp"),
            duong_dan_video: GString::from(format!("{}bai_hoc/video/v1.mp4", lay_duong_dan_goc())),
            che_do_sua: false,
            vi_tri_dang_sua: -1,
            cac_moc: Vec::new(),
            bai_hoc_mo: None,
        }
    }

    fn ready(&mut self) {
        self.base_mut().set_process_input(true);
        let obj = self.to_gd();
        if let Some(mut b) = self.base_mut().try_get_node_as::<Button>("ThanhTren/HBox/MoJson_Btn") {
            b.connect("pressed", &Callable::from_object_method(&obj, "_mo_popup_mo"));
        }
        if
            let Some(mut b) = self
                .base_mut()
                .try_get_node_as::<Button>("ThanhTren/HBox/LuuJson_Btn")
        {
            b.connect("pressed", &Callable::from_object_method(&obj, "_mo_popup_luu"));
        }
        if let Some(mut b) = self.base_mut().try_get_node_as::<Button>("ThanhTren/HBox/VeMenu_Btn") {
            b.connect("pressed", &Callable::from_object_method(&obj, "_ve_menu_chinh"));
        }
        if
            let Some(mut b) = self
                .base_mut()
                .try_get_node_as::<Button>("KhungChinh/VBox/HangVideo/ChonVideo_Btn")
        {
            b.connect("pressed", &Callable::from_object_method(&obj, "_mo_popup_video"));
        }
        if
            let Some(mut b) = self
                .base_mut()
                .try_get_node_as::<Button>("KhungChinh/VBox/HangThemMoc/ThemMoc_Btn")
        {
            b.connect("pressed", &Callable::from_object_method(&obj, "_khi_bam_them_moc"));
        }
        if
            let Some(mut b) = self
                .base_mut()
                .try_get_node_as::<Button>("KhungChinh/VBox/HangThemMoc/XoaMoc_Btn")
        {
            b.connect("pressed", &Callable::from_object_method(&obj, "_khi_bam_xoa_moc"));
        }
        if
            let Some(mut list) = self
                .base_mut()
                .try_get_node_as::<ItemList>("KhungChinh/VBox/DanhSachMoc")
        {
            list.connect(
                "item_selected",
                &Callable::from_object_method(&obj, "_khi_chon_moc_trong_list")
            );
        }
        if let Some(mut d) = self.base_mut().try_get_node_as::<FileDialog>("HopThoaiChonVideo") {
            d.connect("file_selected", &Callable::from_object_method(&obj, "_khi_chon_file_video"));
        }
        if let Some(mut d) = self.base_mut().try_get_node_as::<FileDialog>("HopThoaiLuuJson") {
            d.connect("file_selected", &Callable::from_object_method(&obj, "luu_bai_hoc_json"));
        }
        if let Some(mut d) = self.base_mut().try_get_node_as::<FileDialog>("HopThoaiMoJson") {
            d.connect("file_selected", &Callable::from_object_method(&obj, "mo_bai_hoc_json"));
        }
        // Bắt sự kiện kéo thả file từ hệ điều hành vào cửa sổ Godot
        if let Some(mut window) = self.base().get_window() {
            window.connect(
                "files_dropped",
                &Callable::from_object_method(&obj, "khi_keo_tha_file")
            );
        }
    }

    fn input(&mut self, event: Gd<InputEvent>) {
        let Ok(key_event) = event.try_cast::<InputEventKey>() else {
            return;
        };
        if !key_event.is_pressed() || key_event.is_echo() {
            return;
        }
        if crate::hop_thoai_chon_json::dang_mo_hop_thoai_chon_json(&*self.base()) {
            return;
        }
        for path in ["HopThoaiChonVideo", "HopThoaiLuuJson", "HopThoaiMoJson"] {
            if let Some(d) = self.base().try_get_node_as::<FileDialog>(path) {
                if d.is_visible() {
                    return;
                }
            }
        }
        let key = key_event.get_keycode();
        let ctrl = key_event.is_ctrl_pressed();
        if let Some(mut vp) = self.base().get_viewport() {
            if let Some(mut focus) = vp.gui_get_focus_owner() {
                if focus.is_class("LineEdit") || focus.is_class("TextEdit") || focus.is_class("SpinBox") {
                    if key == Key::ESCAPE {
                        focus.release_focus();
                        vp.set_input_as_handled();
                    }
                    return;
                }
            }
        }
        let mut handled = true;
        if ctrl {
            match key {
                Key::S => self._mo_popup_luu(),
                Key::O => self._mo_popup_mo(),
                _ => handled = false,
            }
        } else if key == Key::DELETE {
            self._khi_bam_xoa_moc();
        } else {
            handled = false;
        }
        if handled {
            if let Some(mut vp) = self.base().get_viewport() {
                vp.set_input_as_handled();
            }
        }
    }
}

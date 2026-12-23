use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, SystemTime};

use godot::{
    builtin::{Callable, Color, GString, Variant},
    classes::{
        Button, CheckButton, Control, FileDialog, IControl, InputEvent, InputEventKey, ItemList,
        Label, LineEdit, PackedScene, TranslationServer, VBoxContainer,
    },
    global::Key,
    obj::{Base, Gd, NewAlloc, WithBaseField},
    prelude::{godot_api, GodotClass},
    tools::load,
};

use crate::{
    ban_phim_midi::BanPhimMidi,
    doc_sheet_json::{doc_file_nghe_tim_json, luu_file_nghe_tim_json, NgheTimNotJson},
    sf2_read,
};

#[derive(GodotClass)]
#[class(base = Control)]
pub struct TaoNgheNot {
    #[base]
    base: Base<Control>,

    ten_bai_hoc: GString,
    nguoi_tao: GString,
    che_do_sua: bool,
    vi_tri_dang_sua: i32,

    danh_sach_bai: Vec<String>,
    cac_ghi_chu: Vec<String>,
    phim_dang_giu: Vec<i32>,
    bai_hoc_mo: Option<String>,
    phat_am_the_he: Arc<AtomicU64>,
}

#[godot_api]
impl TaoNgheNot {
    fn hien_thong_bao(&self, noi_dung: &str, loai: &str) {
        if let Some(mut tb) = self.base().try_get_node_as::<crate::thong_bao::ThongBao>("ThongBao") {
            let noi_dung = GString::from(noi_dung);
            match loai {
                "loi" => tb.bind_mut().thong_bao_loi(noi_dung),
                "canh_bao" => tb.bind_mut().thong_bao_canh_bao(noi_dung),
                _ => tb.bind_mut().thong_bao_thanh_cong(noi_dung),
            }
        }
    }

    // ==================== GETTERS & SETTERS ====================
    #[func]
    pub fn set_ten_bai_hoc(&mut self, ten: GString) {
        self.ten_bai_hoc = ten.clone();
        if let Some(mut input) = self
            .base_mut()
            .try_get_node_as::<LineEdit>("KhungSoan/VBox/HangThongTin/TenBai_Input")
        {
            input.set_text(&ten);
        }
    }

    #[func]
    pub fn get_ten_bai_hoc(&self) -> GString {
        if let Some(input) = self
            .base()
            .try_get_node_as::<LineEdit>("KhungSoan/VBox/HangThongTin/TenBai_Input")
        {
            return input.get_text();
        }
        self.ten_bai_hoc.clone()
    }

    #[func]
    pub fn set_nguoi_tao(&mut self, nguoi: GString) {
        self.nguoi_tao = nguoi.clone();
        if let Some(mut input) = self
            .base_mut()
            .try_get_node_as::<LineEdit>("KhungSoan/VBox/HangThongTin/NguoiTao_Input")
        {
            input.set_text(&nguoi);
        }
    }

    #[func]
    pub fn get_nguoi_tao(&self) -> GString {
        if let Some(input) = self
            .base()
            .try_get_node_as::<LineEdit>("KhungSoan/VBox/HangThongTin/NguoiTao_Input")
        {
            return input.get_text();
        }
        self.nguoi_tao.clone()
    }

    // ==================== CHẾ ĐỘ BẬT/TẮT THÊM HOẶC SỬA ====================
    #[func]
    pub fn set_che_do_sua(&mut self, bat: bool) {
        self.che_do_sua = bat;
        if !bat {
            self.vi_tri_dang_sua = -1;
        }
        if let Some(mut btn) = self
            .base_mut()
            .try_get_node_as::<Button>("KhungSoan/VBox/HangGhiChu/ThemCau_Btn")
        {
            btn.set_text(
                &TranslationServer::singleton()
                    .translate(if bat { "TAONGHE_SAVE_QUESTION_EDIT" } else { "TAONGHE_ADD_QUESTION" })
                    .to_string(),
            );
        }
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

    // ==================== LẤY THÔNG TIN CƠ BẢN ====================
    #[func]
    pub fn lay_so_luong_cau(&self) -> i32 {
        self.danh_sach_bai.len() as i32
    }

    #[func]
    pub fn kiem_tra_hop_le(&self) -> bool {
        !self.get_ten_bai_hoc().to_string().trim().is_empty() && !self.danh_sach_bai.is_empty()
    }

    #[func]
    pub fn lay_thong_tin_co_ban(&self) -> GString {
        GString::from(format!(
            "Bài Nghe Nốt: {} | Tác giả: {} | Số câu: {} | Chế độ: {}",
            self.get_ten_bai_hoc(),
            self.get_nguoi_tao(),
            self.danh_sach_bai.len(),
            if self.che_do_sua { "SỬA" } else { "THÊM" }
        ))
    }

    // ==================== NHẬN PHÍM MIDI & SOẠN CÂU HỎI ====================
    #[func]
    fn _khi_bam_midi(&mut self, so_phim: i32) {
        if !self.base().is_visible_in_tree() {
            return;
        }

        let gop_hop_am = self
            .base()
            .try_get_node_as::<CheckButton>("KhungSoan/VBox/HangSoanCau/GopHopAm_Check")
            .map(|c| c.is_pressed())
            .unwrap_or(true);
        let dang_giu_phim = !self.phim_dang_giu.is_empty();

        if let Some(mut input) = self
            .base_mut()
            .try_get_node_as::<LineEdit>("KhungSoan/VBox/HangSoanCau/ChuoiNot_Input")
        {
            let mut txt = input.get_text().to_string().trim().to_string();
            if gop_hop_am && dang_giu_phim && !txt.is_empty() {
                txt = format!("{}_{}", txt, so_phim);
            } else if txt.is_empty() {
                txt = so_phim.to_string();
            } else {
                txt = format!("{} {}", txt, so_phim);
            }
            input.set_text(&txt);
        }
        if !self.phim_dang_giu.contains(&so_phim) {
            self.phim_dang_giu.push(so_phim);
        }
        self.cap_nhat_xem_truoc_ten_not();
    }

    #[func]
    fn _khi_nha_midi(&mut self, so_phim: i32) {
        if !self.base().is_visible_in_tree() {
            return;
        }

        self.phim_dang_giu.retain(|&x| x != so_phim);
    }

    #[func]
    pub fn xoa_not_cuoi(&mut self) {
        if let Some(mut input) = self
            .base_mut()
            .try_get_node_as::<LineEdit>("KhungSoan/VBox/HangSoanCau/ChuoiNot_Input")
        {
            let txt = input.get_text().to_string();
            let mut parts: Vec<&str> = txt.split_whitespace().collect();
            parts.pop();
            input.set_text(&parts.join(" "));
        }
        self.cap_nhat_xem_truoc_ten_not();
    }

    #[func]
    fn _khi_doi_chuoi_not(&mut self, _text_moi: GString) {
        self.cap_nhat_xem_truoc_ten_not();
    }

    fn cap_nhat_xem_truoc_ten_not(&mut self) {
        let chuoi = self
            .base()
            .try_get_node_as::<LineEdit>("KhungSoan/VBox/HangSoanCau/ChuoiNot_Input")
            .map(|l| l.get_text().to_string())
            .unwrap_or_default();

        let ten_dich = crate::check_ten_not::dich_chuoi_so_thanh_ten_not(&chuoi);
        let hien_thi = if ten_dich.is_empty() {
            TranslationServer::singleton()
                .translate("TAONGHE_NOTE_PREVIEW_HINT")
                .to_string()
        } else {
            let template = TranslationServer::singleton().translate("TAONGHE_NOTE_NAME").to_string();
            template.replace("%s", &ten_dich)
        };

        if let Some(mut lbl) = self
            .base_mut()
            .try_get_node_as::<Label>("KhungSoan/VBox/NhanXemTruocNot")
        {
            lbl.set_text(&hien_thi);
        }

        if let Some(mut input) = self
            .base_mut()
            .try_get_node_as::<LineEdit>("KhungSoan/VBox/HangSoanCau/ChuoiNot_Input")
        {
            input.set_tooltip_text(&hien_thi);
        }
    }

    #[func]
    pub fn them_hoac_sua_cau(&mut self, chuoi_not: GString, ghi_chu: GString) {
        let cn = chuoi_not.to_string().trim().to_string();
        if cn.is_empty() {
            return;
        }
        let gc = ghi_chu.to_string().trim().to_string();

        if self.che_do_sua
            && self.vi_tri_dang_sua >= 0
            && (self.vi_tri_dang_sua as usize) < self.danh_sach_bai.len()
        {
            let idx = self.vi_tri_dang_sua as usize;
            self.danh_sach_bai[idx] = cn;
            if self.cac_ghi_chu.len() < self.danh_sach_bai.len() {
                self.cac_ghi_chu.resize(self.danh_sach_bai.len(), String::new());
            }
            self.cac_ghi_chu[idx] = gc;
            self.set_che_do_sua(false);
        } else {
            self.danh_sach_bai.push(cn);
            if self.cac_ghi_chu.len() + 1 < self.danh_sach_bai.len() {
                self.cac_ghi_chu.resize(self.danh_sach_bai.len() - 1, String::new());
            }
            self.cac_ghi_chu.push(gc);
        }
        self.lam_moi_danh_sach_ui();
        self.hien_thong_bao(
            &TranslationServer::singleton().translate("TAONGHE_QUESTIONS_UPDATED").to_string(),
            "thanh_cong",
        );
    }

    #[func]
    fn _khi_bam_them_cau(&mut self) {
        let cn = self
            .base()
            .try_get_node_as::<LineEdit>("KhungSoan/VBox/HangSoanCau/ChuoiNot_Input")
            .map(|l| l.get_text())
            .unwrap_or_default();
        let gc = self
            .base()
            .try_get_node_as::<LineEdit>("KhungSoan/VBox/HangGhiChu/GhiChu_Input")
            .map(|l| l.get_text())
            .unwrap_or_default();

        self.them_hoac_sua_cau(cn, gc);

        if let Some(mut l1) = self
            .base_mut()
            .try_get_node_as::<LineEdit>("KhungSoan/VBox/HangSoanCau/ChuoiNot_Input")
        {
            l1.set_text("");
        }
        if let Some(mut l2) = self
            .base_mut()
            .try_get_node_as::<LineEdit>("KhungSoan/VBox/HangGhiChu/GhiChu_Input")
        {
            l2.set_text("");
        }
        self.cap_nhat_xem_truoc_ten_not();
    }

    #[func]
    fn _khi_chon_cau(&mut self, idx: i64) {
        let i = idx as usize;
        if i < self.danh_sach_bai.len() {
            let cn = self.danh_sach_bai[i].clone();
            let gc = self.cac_ghi_chu.get(i).cloned().unwrap_or_default();
            self.vi_tri_dang_sua = idx as i32;

            if let Some(mut l1) = self
                .base_mut()
                .try_get_node_as::<LineEdit>("KhungSoan/VBox/HangSoanCau/ChuoiNot_Input")
            {
                l1.set_text(&cn);
            }
            if let Some(mut l2) = self
                .base_mut()
                .try_get_node_as::<LineEdit>("KhungSoan/VBox/HangGhiChu/GhiChu_Input")
            {
                l2.set_text(&gc);
            }
            self.cap_nhat_xem_truoc_ten_not();
        }
    }

    #[func]
    pub fn cap_nhat_cau_dang_chon(&mut self) {
        self.set_che_do_sua(true);
        self._khi_bam_them_cau();
    }

    #[func]
    pub fn xoa_cau_dang_chon(&mut self) {
        let chon = self
            .base()
            .try_get_node_as::<ItemList>("KhungSoan/VBox/DanhSachCau")
            .map(|mut l| l.get_selected_items())
            .unwrap_or_default();
        if let Some(idx) = chon.get(0) {
            let i = idx as usize;
            if i < self.danh_sach_bai.len() {
                self.danh_sach_bai.remove(i);
                if i < self.cac_ghi_chu.len() {
                    self.cac_ghi_chu.remove(i);
                }
                self.set_che_do_sua(false);
                self.lam_moi_danh_sach_ui();
                self.hien_thong_bao(
                    &TranslationServer::singleton().translate("TAONGHE_QUESTION_DELETED").to_string(),
                    "thanh_cong",
                );
            }
        }
    }

    #[func]
    pub fn lam_moi_danh_sach_ui(&mut self) {
        let danh_sach_bai = self.danh_sach_bai.clone();
        let cac_ghi_chu = self.cac_ghi_chu.clone();
        if let Some(mut list) = self
            .base_mut()
            .try_get_node_as::<ItemList>("KhungSoan/VBox/DanhSachCau")
        {
            list.clear();
            for (i, cn) in danh_sach_bai.iter().enumerate() {
                let gc = cac_ghi_chu.get(i).map(|s| s.as_str()).unwrap_or("");
                let ten_not = crate::check_ten_not::dich_chuoi_so_thanh_ten_not(cn);
                list.add_item(&format!(
                    "Câu {}:  [{}]  ➔  🎵 {}   —   Ghi chú: {}",
                    i + 1,
                    cn,
                    ten_not,
                    gc
                ));
            }
        }
    }

    // ==================== NGHE THỬ & CHƠI THỬ ====================
    fn huy_phat_thu(&self) {
        self.phat_am_the_he.fetch_add(1, Ordering::SeqCst);
    }

    fn phat_chuoi_not(&self, mut ban_phim: Gd<BanPhimMidi>, chuoi: &str) {
        let mut cac_buoc: Vec<Vec<i32>> = Vec::new();
        for buoc in chuoi.split_whitespace() {
            let mut hop_am = Vec::new();
            for n_str in buoc.split('_') {
                if let Ok(so_phim) = n_str.trim().parse::<i32>() {
                    hop_am.push(so_phim);
                }
            }
            if !hop_am.is_empty() {
                cac_buoc.push(hop_am);
            }
        }
        if cac_buoc.is_empty() {
            return;
        }

        let mau_to = Color::from_rgba(0.25, 0.85, 1.0, 0.85);
        {
            let mut bp = ban_phim.bind_mut();
            bp.dung_to_tat_ca_phim();
            for hop_am in &cac_buoc {
                for &so_phim in hop_am {
                    bp.to_phim(so_phim, mau_to);
                }
            }
        }

        let counter = Arc::clone(&self.phat_am_the_he);
        let the_he = counter.fetch_add(1, Ordering::SeqCst) + 1;
        thread::spawn(move || {
            for hop_am in cac_buoc {
                if counter.load(Ordering::SeqCst) != the_he {
                    break;
                }
                for &so_phim in &hop_am {
                    sf2_read::bat_not_nhac(so_phim + 24, 100);
                }
                let mut bi_huy = false;
                for _ in 0..20 {
                    if counter.load(Ordering::SeqCst) != the_he {
                        bi_huy = true;
                        break;
                    }
                    thread::sleep(Duration::from_millis(24));
                }
                for &so_phim in &hop_am {
                    sf2_read::tat_not_nhac(so_phim + 24);
                }
                if bi_huy {
                    break;
                }
                for _ in 0..7 {
                    if counter.load(Ordering::SeqCst) != the_he {
                        return;
                    }
                    thread::sleep(Duration::from_millis(24));
                }
            }
        });
    }

    #[func]
    pub fn nghe_thu_cau_hien_tai(&mut self) {
        let mut chuoi = self
            .base()
            .try_get_node_as::<LineEdit>("KhungSoan/VBox/HangSoanCau/ChuoiNot_Input")
            .map(|l| l.get_text().to_string())
            .unwrap_or_default();

        if chuoi.trim().is_empty() && self.vi_tri_dang_sua >= 0 {
            if let Some(c) = self.danh_sach_bai.get(self.vi_tri_dang_sua as usize) {
                chuoi = c.clone();
            }
        }
        if let Some(bp) = self.base().try_get_node_as::<BanPhimMidi>("MIDI/BanPhimPiano") {
            self.phat_chuoi_not(bp, &chuoi);
        }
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
    pub fn luu_bai_hoc_json(&mut self, path: GString) -> bool {
        let path_str = path.to_string();
        let data = NgheTimNotJson {
            ten_bai_hoc: self.get_ten_bai_hoc().to_string().trim().to_string(),
            nguoi_tao: self.get_nguoi_tao().to_string().trim().to_string(),
            danh_sach_bai: self.danh_sach_bai.clone(),
            cac_ghi_chu: self.cac_ghi_chu.clone(),
            cac_mau_not: Vec::new(),
            hien_thi_ban_tay: false,
        };
        let ket_qua = luu_file_nghe_tim_json(&path_str, &data);
        let la_file_tam = path_str.starts_with("user://temp_");
        if ket_qua && !la_file_tam {
            self.bai_hoc_mo = Some(path_str);
        }
        if !la_file_tam || !ket_qua {
            let thong_bao = if ket_qua {
                TranslationServer::singleton().translate("TAONGHE_SAVE_SUCCESS").to_string()
            } else {
                TranslationServer::singleton().translate("TAONGHE_SAVE_ERROR").to_string()
            };
            self.hien_thong_bao(
                &thong_bao,
                if ket_qua { "thanh_cong" } else { "loi" },
            );
        }
        ket_qua
    }

    #[func]
    pub fn mo_bai_hoc_json(&mut self, path: GString) -> bool {
        let path_str = path.to_string();
        if let Some(data) = doc_file_nghe_tim_json(&path_str) {
            if !path_str.starts_with("user://temp_") {
                self.bai_hoc_mo = Some(path_str);
            }
            self.set_ten_bai_hoc(GString::from(data.ten_bai_hoc));
            self.set_nguoi_tao(GString::from(data.nguoi_tao));
            self.danh_sach_bai = data.danh_sach_bai;
            self.cac_ghi_chu = data.cac_ghi_chu;
            if self.cac_ghi_chu.len() < self.danh_sach_bai.len() {
                self.cac_ghi_chu.resize(self.danh_sach_bai.len(), String::new());
            }
            self.set_che_do_sua(false);
            self.lam_moi_danh_sach_ui();
            self.hien_thong_bao(
                &TranslationServer::singleton().translate("TAONGHE_OPEN_SUCCESS").to_string(),
                "thanh_cong",
            );
            return true;
        }
        self.hien_thong_bao(
            &TranslationServer::singleton().translate("TAONGHE_OPEN_ERROR").to_string(),
            "loi",
        );
        false
    }

    #[func]
    pub fn choi_thu_bai_hoc(&mut self) {
        self.huy_phat_thu();
        if self.danh_sach_bai.is_empty() {
            self._khi_bam_them_cau();
        }
        if self.danh_sach_bai.is_empty() {
            self.hien_thong_bao(
                &TranslationServer::singleton().translate("TAONGHE_TEST_REQUIRES_QUESTION").to_string(),
                "canh_bao",
            );
            return;
        }
        let temp_path = GString::from("user://temp_nghe_not_test.json");
        self.luu_bai_hoc_json(temp_path.clone());

        let scene_mau = load::<PackedScene>("res://scene/phanchoi/HocNgheNot.tscn");
        if let Some(mut node_moi) = scene_mau.instantiate() {
            node_moi.set("duong_dan_bai_hoc", &Variant::from(temp_path));
            node_moi.set("che_do_choi_thu", &Variant::from(true));
            if let Ok(mut ctrl_moi) = node_moi.clone().try_cast::<Control>() {
                ctrl_moi.set_z_index(100);
            }

            let obj = self.to_gd();
            node_moi.connect(
                "tree_exited",
                &Callable::from_object_method(&obj, "_khi_dong_choi_thu"),
            );

            if let Some(tree) = self.base().get_tree() {
                if let Some(mut root) = tree.get_root() {
                    root.add_child(&node_moi);
                }
            }
            self.phim_dang_giu.clear();
            self.base_mut().set_visible(false);
        }
    }

    #[func]
    fn _khi_dong_choi_thu(&mut self) {
        self.base_mut().set_visible(true);
        if let Some(mut bp) = self.base().try_get_node_as::<BanPhimMidi>("MIDI/BanPhimPiano") {
            bp.bind_mut().kiem_tra_dau_vao();
        }
    }

    #[func]
    pub fn luu_thanh_file_moi(&mut self) {
        let ten_bai = self.get_ten_bai_hoc().to_string().trim().replace(" ", "_").to_lowercase();

        if let Some(mut d) = self.base_mut().try_get_node_as::<FileDialog>("HopThoaiLuuJson") {
            d.set_current_dir(&GString::from(format!("{}bai_hoc/nghe_va_doan_not", crate::ham_phu::lay_duong_dan_goc())));

            let id_ngau_nhien = SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs();

            let ten_file_moi = if ten_bai.is_empty() {
                format!("nghe_not_{}.json", id_ngau_nhien)
            } else {
                format!("{}_{}.json", ten_bai, id_ngau_nhien)
            };

            d.set_current_file(&GString::from(&ten_file_moi));
            d.popup_centered();
        }
    }

    #[func]
    fn _mo_popup_luu(&mut self) {
        if let Some(duong_dan_cu) = self.bai_hoc_mo.clone().filter(|p| !p.trim().is_empty()) {
            if let Some(mut d) = self.base_mut().try_get_node_as::<FileDialog>("HopThoaiLuuJson") {
                let chuan = duong_dan_cu.replace('\\', "/");
                if let Some((thu_muc, ten_file)) = chuan.rsplit_once('/') {
                    if !thu_muc.is_empty() {
                        d.set_current_dir(&GString::from(thu_muc));
                    }
                    d.set_current_file(&GString::from(ten_file));
                } else {
                    d.set_current_file(&GString::from(&chuan));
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
            .mo_chon(GString::from("nghe_va_doan_not"), GString::from("mo_nghe_not"));
    }

    #[func]
    fn _khi_chon_json_tu_hop_thoai(&mut self, duong_dan: GString, _muc_dich: GString) {
        let _ = self.mo_bai_hoc_json(duong_dan);
    }

    #[func]
    fn _khi_duyet_tep_ngoai(&mut self, _muc_dich: GString) {
        if let Some(mut d) = self.base_mut().try_get_node_as::<FileDialog>("HopThoaiMoJson") {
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
impl IControl for TaoNgheNot {
    fn init(base: Base<Control>) -> Self {
        Self {
            base,
            ten_bai_hoc: GString::new(),
            nguoi_tao: GString::from("timekp"),
            che_do_sua: false,
            vi_tri_dang_sua: -1,
            danh_sach_bai: Vec::new(),
            cac_ghi_chu: Vec::new(),
            phim_dang_giu: Vec::new(),
            bai_hoc_mo: None,
            phat_am_the_he: Arc::new(AtomicU64::new(0)),
        }
    }

    fn ready(&mut self) {
        self.base_mut().set_process_input(true);
        let obj = self.to_gd();
        if let Some(mut input) = self
            .base_mut()
            .try_get_node_as::<LineEdit>("KhungSoan/VBox/HangSoanCau/ChuoiNot_Input")
        {
            input.connect(
                "text_changed",
                &Callable::from_object_method(&obj, "_khi_doi_chuoi_not"),
            );
        }
        if self
            .base()
            .try_get_node_as::<Label>("KhungSoan/VBox/NhanXemTruocNot")
            .is_none()
        {
            if let Some(mut vbox) = self.base_mut().try_get_node_as::<VBoxContainer>("KhungSoan/VBox") {
                let mut lbl = Label::new_alloc();
                lbl.set_name("NhanXemTruocNot");
                lbl.set_text(
                    &TranslationServer::singleton()
                        .translate("TAONGHE_NOTE_PREVIEW_HINT")
                        .to_string(),
                );
                lbl.add_theme_color_override("font_color", Color::from_rgba(0.45, 0.9, 1.0, 1.0));
                lbl.add_theme_font_size_override("font_size", 20);
                vbox.add_child(&lbl);

                if let Some(hang_soan) = vbox.try_get_node_as::<Control>("HangSoanCau") {
                    let idx = hang_soan.get_index();
                    vbox.move_child(&lbl, idx + 1);
                }
            }
        }
        if let Some(mut bp) = self.base_mut().try_get_node_as::<BanPhimMidi>("MIDI/BanPhimPiano") {
            bp.connect("phim_vua_duoc_bam", &Callable::from_object_method(&obj, "_khi_bam_midi"));
            bp.connect("phim_vua_duoc_nha", &Callable::from_object_method(&obj, "_khi_nha_midi"));
        }
        if let Some(mut b) = self.base_mut().try_get_node_as::<Button>("ThanhTren/HBox/NgheThu_Btn") {
            b.connect("pressed", &Callable::from_object_method(&obj, "nghe_thu_cau_hien_tai"));
        }
        if let Some(mut b) = self.base_mut().try_get_node_as::<Button>("ThanhTren/HBox/ChoiThuBai_Btn") {
            b.connect("pressed", &Callable::from_object_method(&obj, "choi_thu_bai_hoc"));
        }
        if let Some(mut b) = self.base_mut().try_get_node_as::<Button>("ThanhTren/HBox/MoJson_Btn") {
            b.connect("pressed", &Callable::from_object_method(&obj, "_mo_popup_mo"));
        }
        if let Some(mut b) = self.base_mut().try_get_node_as::<Button>("ThanhTren/HBox/LuuJson_Btn") {
            b.connect("pressed", &Callable::from_object_method(&obj, "_mo_popup_luu"));
        }
        if let Some(mut b) = self.base_mut().try_get_node_as::<Button>("ThanhTren/HBox/VeMenu_Btn") {
            b.connect("pressed", &Callable::from_object_method(&obj, "_ve_menu_chinh"));
        }
        if let Some(mut b) = self
            .base_mut()
            .try_get_node_as::<Button>("KhungSoan/VBox/HangSoanCau/XoaCuoi_Btn")
        {
            b.connect("pressed", &Callable::from_object_method(&obj, "xoa_not_cuoi"));
        }
        if let Some(mut b) = self
            .base_mut()
            .try_get_node_as::<Button>("KhungSoan/VBox/HangGhiChu/ThemCau_Btn")
        {
            b.connect("pressed", &Callable::from_object_method(&obj, "_khi_bam_them_cau"));
        }
        if let Some(mut b) = self
            .base_mut()
            .try_get_node_as::<Button>("KhungSoan/VBox/HangGhiChu/CapNhatCau_Btn")
        {
            b.connect("pressed", &Callable::from_object_method(&obj, "cap_nhat_cau_dang_chon"));
        }
        if let Some(mut b) = self
            .base_mut()
            .try_get_node_as::<Button>("KhungSoan/VBox/HangGhiChu/XoaCau_Btn")
        {
            b.connect("pressed", &Callable::from_object_method(&obj, "xoa_cau_dang_chon"));
        }
        if let Some(mut list) = self
            .base_mut()
            .try_get_node_as::<ItemList>("KhungSoan/VBox/DanhSachCau")
        {
            list.connect("item_selected", &Callable::from_object_method(&obj, "_khi_chon_cau"));
        }
        if let Some(mut d) = self.base_mut().try_get_node_as::<FileDialog>("HopThoaiLuuJson") {
            d.connect("file_selected", &Callable::from_object_method(&obj, "luu_bai_hoc_json"));
        }
        if let Some(mut d) = self.base_mut().try_get_node_as::<FileDialog>("HopThoaiMoJson") {
            d.connect("file_selected", &Callable::from_object_method(&obj, "mo_bai_hoc_json"));
        }
    }

    fn input(&mut self, event: Gd<InputEvent>) {
        if !self.base().is_visible_in_tree() {
            return;
        }
        let Ok(key_event) = event.try_cast::<InputEventKey>() else {
            return;
        };
        if !key_event.is_pressed() || key_event.is_echo() {
            return;
        }
        if crate::hop_thoai_chon_json::dang_mo_hop_thoai_chon_json(&*self.base()) {
            return;
        }
        for path in ["HopThoaiLuuJson", "HopThoaiMoJson"] {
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
            self.xoa_cau_dang_chon();
        } else {
            handled = false;
        }
        if handled {
            if let Some(mut vp) = self.base().get_viewport() {
                vp.set_input_as_handled();
            }
        }
    }

    fn exit_tree(&mut self) {
        self.huy_phat_thu();
    }
}
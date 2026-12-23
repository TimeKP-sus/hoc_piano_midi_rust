use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, SystemTime};

use godot::{
    builtin::{varray, Callable, Color, GString, Variant},
    classes::{
        control::CursorShape, Button, CheckButton, Control, FileDialog, HBoxContainer, IControl,
        InputEvent, InputEventKey, ItemList, Label, LineEdit, PackedScene, StyleBoxFlat,
        TranslationServer,
    },
    global::Key,
    obj::{Base, Gd, NewAlloc, NewGd, WithBaseField},
    prelude::{godot_api, GodotClass},
    tools::load,
};

use crate::{
    ban_phim_midi::BanPhimMidi,
    ban_tay::BanTay,
    doc_sheet_json::{NgheTimNotJson, doc_file_nghe_tim_json, luu_file_nghe_tim_json},
    sf2_read,
    thong_bao,
};

#[derive(GodotClass)]
#[class(base = Control)]
pub struct TaoTimNot {
    #[base]
    base: Base<Control>,

    ten_bai_hoc: GString,
    nguoi_tao: GString,
    che_do_sua: bool,
    vi_tri_dang_sua: i32,

    danh_sach_bai: Vec<String>,
    cac_ghi_chu: Vec<String>,
    cac_mau_not: Vec<String>,
    ma_ngon_dang_chon: String,
    phim_dang_giu: Vec<i32>,
    bai_hoc_mo: Option<String>,
    phat_am_the_he: Arc<AtomicU64>,
}

#[godot_api]
impl TaoTimNot {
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
                    .translate(if bat { "TAOTIM_SAVE_STEP_EDIT" } else { "TAOTIM_ADD_STEP" })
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
    pub fn lay_so_luong_buoc(&self) -> i32 {
        self.danh_sach_bai.len() as i32
    }

    #[func]
    pub fn kiem_tra_hop_le(&self) -> bool {
        !self.get_ten_bai_hoc().to_string().trim().is_empty() && !self.danh_sach_bai.is_empty()
    }

    #[func]
    pub fn lay_thong_tin_co_ban(&self) -> GString {
        GString::from(format!(
            "Bài Tìm Nốt: {} | Tác giả: {} | Số bước: {} | Chế độ: {}",
            self.get_ten_bai_hoc(),
            self.get_nguoi_tao(),
            self.danh_sach_bai.len(),
            if self.che_do_sua { "SỬA" } else { "THÊM" }
        ))
    }

    // ==================== BẢNG CHỌN TAY/NGÓN TRỰC QUAN ====================
    fn chuan_hoa_ma_ngon(token: &str) -> String {
        let s = token.trim().to_ascii_lowercase();
        if s.is_empty() || s == "-" || s == "0" || s == "none" || s == "khong" {
            return String::new();
        }
        if let Some(rest) = s.strip_prefix('t') {
            if matches!(rest, "1" | "2" | "3" | "4" | "5") {
                return format!("t{}", rest);
            }
        }
        if let Some(rest) = s.strip_prefix('p') {
            if matches!(rest, "1" | "2" | "3" | "4" | "5") {
                return format!("p{}", rest);
            }
        }
        if matches!(s.as_str(), "1" | "2" | "3" | "4" | "5") {
            return s;
        }
        String::new()
    }

    fn phan_tich_chuoi_not(chuoi: &str) -> Vec<Vec<i32>> {
        let mut ds = Vec::new();
        for cum in chuoi.split_whitespace() {
            let mut hop_am = Vec::new();
            for s in cum.split('_') {
                if let Ok(id) = s.trim().parse::<i32>() {
                    if (0..=83).contains(&id) {
                        hop_am.push(id);
                    }
                }
            }
            if !hop_am.is_empty() {
                ds.push(hop_am);
            }
        }
        ds
    }

    fn phan_tich_va_can_bang_mau(ds_not: &[Vec<i32>], chuoi_mau: &str) -> Vec<Vec<String>> {
        let cac_cum_mau: Vec<&str> = chuoi_mau.split_whitespace().collect();
        let mut ket_qua = Vec::with_capacity(ds_not.len());
        for (i, hop_am) in ds_not.iter().enumerate() {
            let tokens: Vec<&str> = cac_cum_mau
                .get(i)
                .map(|s| s.split('_').collect())
                .unwrap_or_default();
            let mut mau_cum = Vec::with_capacity(hop_am.len());
            for j in 0..hop_am.len() {
                let ma = tokens
                    .get(j)
                    .map(|t| Self::chuan_hoa_ma_ngon(t))
                    .unwrap_or_default();
                mau_cum.push(ma);
            }
            ket_qua.push(mau_cum);
        }
        ket_qua
    }

    fn ghep_chuoi_mau(ds_mau: &[Vec<String>]) -> String {
        let co_bat_ky_mau = ds_mau.iter().any(|c| c.iter().any(|m| !m.is_empty()));
        if !co_bat_ky_mau {
            return String::new();
        }
        ds_mau
            .iter()
            .map(|cum| {
                cum.iter()
                    .map(|m| if m.is_empty() { "-" } else { m.as_str() })
                    .collect::<Vec<&str>>()
                    .join("_")
            })
            .collect::<Vec<String>>()
            .join(" ")
    }

    fn mau_nen_theo_ma(ma: &str) -> Color {
        if let Some(mut c) = BanTay::lay_mau_ngon_tu_ma(ma) {
            c.a = 1.0;
            return c;
        }
        Color::from_rgba(0.20, 0.28, 0.38, 0.96)
    }

    fn tao_style_nut(bg: Color, dang_chon: bool, corner: i32) -> Gd<StyleBoxFlat> {
        let mut st = StyleBoxFlat::new_gd();
        st.set_bg_color(bg);
        st.set_corner_radius_all(corner);
        st.set_content_margin_all(4.0);
        if dang_chon {
            st.set_border_width_all(3);
            st.set_border_color(Color::from_rgba(1.0, 1.0, 1.0, 0.98));
            st.set_shadow_size(4);
            st.set_shadow_color(Color::from_rgba(0.45, 0.92, 1.0, 0.65));
        } else {
            st.set_border_width_all(1);
            st.set_border_color(Color::from_rgba(0.05, 0.10, 0.18, 0.85));
        }
        st
    }

    fn dinh_dang_nhan_ma(ma: &str, id_not: i32) -> String {
        if let Some((la_tay_phai, ngon_idx)) = BanTay::phan_tich_ma_ngon(ma, id_not) {
            if la_tay_phai {
                format!("P{}", ngon_idx + 1)
            } else {
                format!("T{}", ngon_idx + 1)
            }
        } else {
            "—".to_string()
        }
    }

    fn cap_nhat_giao_dien_bang_chon_ngon(&mut self) {
        let danh_sach_nut: [(&str, &str); 11] = [
            ("BtnKhongTo", ""),
            ("BtnT5", "t5"),
            ("BtnT4", "t4"),
            ("BtnT3", "t3"),
            ("BtnT2", "t2"),
            ("BtnT1", "t1"),
            ("BtnP1", "p1"),
            ("BtnP2", "p2"),
            ("BtnP3", "p3"),
            ("BtnP4", "p4"),
            ("BtnP5", "p5"),
        ];

        let dang_chon_hien_tai = self.ma_ngon_dang_chon.clone();
        for (ten_nut, ma) in danh_sach_nut {
            let path = format!("KhungSoan/VBox/HangMauNgon/{}", ten_nut);
            if let Some(mut btn) = self.base_mut().try_get_node_as::<Button>(&path) {
                let la_chon = dang_chon_hien_tai == ma;
                let bg = Self::mau_nen_theo_ma(ma);
                let bg_hover = Color::from_rgba(
                    (bg.r * 1.15).min(1.0),
                    (bg.g * 1.15).min(1.0),
                    (bg.b * 1.15).min(1.0),
                    1.0,
                );
                let st_normal = Self::tao_style_nut(bg, la_chon, 8);
                let st_hover = Self::tao_style_nut(bg_hover, true, 8);
                btn.add_theme_stylebox_override("normal", &st_normal);
                btn.add_theme_stylebox_override("hover", &st_hover);
                btn.add_theme_stylebox_override("pressed", &st_hover);
                btn.add_theme_stylebox_override("focus", &st_normal);
                btn.add_theme_color_override(
                    "font_color",
                    if ma == "t4" || ma == "p4" {
                        Color::from_rgba(0.08, 0.08, 0.08, 1.0)
                    } else {
                        Color::from_rgba(1.0, 1.0, 1.0, 1.0)
                    },
                );
                btn.add_theme_color_override(
                    "font_hover_color",
                    if ma == "t4" || ma == "p4" {
                        Color::from_rgba(0.05, 0.05, 0.05, 1.0)
                    } else {
                        Color::from_rgba(1.0, 1.0, 1.0, 1.0)
                    },
                );
            }
        }
    }

    #[func]
    pub fn chon_co_ngon(&mut self, ma: GString) {
        self.ma_ngon_dang_chon = Self::chuan_hoa_ma_ngon(&ma.to_string());
        self.cap_nhat_giao_dien_bang_chon_ngon();
    }

    #[func]
    pub fn gan_ngon_cho_toan_bo_chuoi(&mut self) {
        let chuoi_not = self
            .base()
            .try_get_node_as::<LineEdit>("KhungSoan/VBox/HangSoanCau/ChuoiNot_Input")
            .map(|l| l.get_text().to_string())
            .unwrap_or_default();
        let ds_not = Self::phan_tich_chuoi_not(&chuoi_not);
        if ds_not.is_empty() {
            return;
        }
        let ma = self.ma_ngon_dang_chon.clone();
        let ds_mau: Vec<Vec<String>> = ds_not
            .iter()
            .map(|cum| vec![ma.clone(); cum.len()])
            .collect();
        let chuoi_mau_moi = Self::ghep_chuoi_mau(&ds_mau);
        if let Some(mut input_mau) = self
            .base_mut()
            .try_get_node_as::<LineEdit>("KhungSoan/VBox/HangMauNgon/ChuoiMau_Input")
        {
            input_mau.set_text(&chuoi_mau_moi);
        }
        self.cap_nhat_xem_truoc_ten_not();
    }

    #[func]
    pub fn xoa_tat_ca_mau_chuoi(&mut self) {
        if let Some(mut input_mau) = self
            .base_mut()
            .try_get_node_as::<LineEdit>("KhungSoan/VBox/HangMauNgon/ChuoiMau_Input")
        {
            input_mau.set_text("");
        }
        self.cap_nhat_xem_truoc_ten_not();
    }

    #[func]
    fn _khi_bam_chip_not(&mut self, cum_idx: i64, not_idx: i64) {
        let chuoi_not = self
            .base()
            .try_get_node_as::<LineEdit>("KhungSoan/VBox/HangSoanCau/ChuoiNot_Input")
            .map(|l| l.get_text().to_string())
            .unwrap_or_default();
        let chuoi_mau = self
            .base()
            .try_get_node_as::<LineEdit>("KhungSoan/VBox/HangMauNgon/ChuoiMau_Input")
            .map(|l| l.get_text().to_string())
            .unwrap_or_default();

        let ds_not = Self::phan_tich_chuoi_not(&chuoi_not);
        let mut ds_mau = Self::phan_tich_va_can_bang_mau(&ds_not, &chuoi_mau);
        let ci = cum_idx as usize;
        let ni = not_idx as usize;
        if let Some(cum) = ds_mau.get_mut(ci) {
            if let Some(slot) = cum.get_mut(ni) {
                *slot = self.ma_ngon_dang_chon.clone();
            }
        }
        let chuoi_mau_moi = Self::ghep_chuoi_mau(&ds_mau);
        if let Some(mut input_mau) = self
            .base_mut()
            .try_get_node_as::<LineEdit>("KhungSoan/VBox/HangMauNgon/ChuoiMau_Input")
        {
            input_mau.set_text(&chuoi_mau_moi);
        }
        self.cap_nhat_xem_truoc_ten_not();
    }

    fn to_mau_xem_truoc_ban_phim(&mut self, ds_not: &[Vec<i32>], ds_mau: &[Vec<String>]) {
        if let Some(mut bp) = self
            .base_mut()
            .try_get_node_as::<BanPhimMidi>("MIDI/BanPhimPiano")
        {
            let mut bp_bind = bp.bind_mut();
            bp_bind.dung_to_tat_ca_phim();
            for (ci, cum) in ds_not.iter().enumerate() {
                for (ni, &id_not) in cum.iter().enumerate() {
                    if let Some(ma) = ds_mau.get(ci).and_then(|c| c.get(ni)) {
                        if let Some(mau) = BanTay::lay_mau_ngon_tu_ma(ma) {
                            bp_bind.to_phim(id_not, mau);
                        }
                    }
                }
            }
        }
    }

    // ==================== NHẬN PHÍM MIDI & SOẠN BƯỚC TÌM NỐT ====================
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

        let chuoi_not_cu = self
            .base()
            .try_get_node_as::<LineEdit>("KhungSoan/VBox/HangSoanCau/ChuoiNot_Input")
            .map(|l| l.get_text().to_string())
            .unwrap_or_default();
        let chuoi_mau_cu = self
            .base()
            .try_get_node_as::<LineEdit>("KhungSoan/VBox/HangMauNgon/ChuoiMau_Input")
            .map(|l| l.get_text().to_string())
            .unwrap_or_default();

        let mut ds_not = Self::phan_tich_chuoi_not(&chuoi_not_cu);
        let mut ds_mau = Self::phan_tich_va_can_bang_mau(&ds_not, &chuoi_mau_cu);
        let ma_ngon = self.ma_ngon_dang_chon.clone();

        if gop_hop_am && dang_giu_phim && !ds_not.is_empty() {
            if let Some(cum_cuoi) = ds_not.last_mut() {
                cum_cuoi.push(so_phim);
            }
            if let Some(mau_cuoi) = ds_mau.last_mut() {
                mau_cuoi.push(ma_ngon);
            }
        } else {
            ds_not.push(vec![so_phim]);
            ds_mau.push(vec![ma_ngon]);
        }

        let chuoi_not_moi = ds_not
            .iter()
            .map(|c| {
                c.iter()
                    .map(|id| id.to_string())
                    .collect::<Vec<String>>()
                    .join("_")
            })
            .collect::<Vec<String>>()
            .join(" ");
        let chuoi_mau_moi = Self::ghep_chuoi_mau(&ds_mau);

        if let Some(mut input) = self
            .base_mut()
            .try_get_node_as::<LineEdit>("KhungSoan/VBox/HangSoanCau/ChuoiNot_Input")
        {
            input.set_text(&chuoi_not_moi);
        }
        if let Some(mut input_mau) = self
            .base_mut()
            .try_get_node_as::<LineEdit>("KhungSoan/VBox/HangMauNgon/ChuoiMau_Input")
        {
            input_mau.set_text(&chuoi_mau_moi);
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
        let chuoi_not_cu = self
            .base()
            .try_get_node_as::<LineEdit>("KhungSoan/VBox/HangSoanCau/ChuoiNot_Input")
            .map(|l| l.get_text().to_string())
            .unwrap_or_default();
        let chuoi_mau_cu = self
            .base()
            .try_get_node_as::<LineEdit>("KhungSoan/VBox/HangMauNgon/ChuoiMau_Input")
            .map(|l| l.get_text().to_string())
            .unwrap_or_default();

        let mut ds_not = Self::phan_tich_chuoi_not(&chuoi_not_cu);
        let mut ds_mau = Self::phan_tich_va_can_bang_mau(&ds_not, &chuoi_mau_cu);
        ds_not.pop();
        ds_mau.pop();

        let chuoi_not_moi = ds_not
            .iter()
            .map(|c| {
                c.iter()
                    .map(|id| id.to_string())
                    .collect::<Vec<String>>()
                    .join("_")
            })
            .collect::<Vec<String>>()
            .join(" ");
        let chuoi_mau_moi = Self::ghep_chuoi_mau(&ds_mau);

        if let Some(mut input) = self
            .base_mut()
            .try_get_node_as::<LineEdit>("KhungSoan/VBox/HangSoanCau/ChuoiNot_Input")
        {
            input.set_text(&chuoi_not_moi);
        }
        if let Some(mut input_mau) = self
            .base_mut()
            .try_get_node_as::<LineEdit>("KhungSoan/VBox/HangMauNgon/ChuoiMau_Input")
        {
            input_mau.set_text(&chuoi_mau_moi);
        }
        self.cap_nhat_xem_truoc_ten_not();
    }

    #[func]
    fn _khi_doi_chuoi_not(&mut self, _text_moi: GString) {
        self.cap_nhat_xem_truoc_ten_not();
    }

    #[func]
    fn _khi_doi_chuoi_mau(&mut self, _text_moi: GString) {
        self.cap_nhat_xem_truoc_ten_not();
    }

    fn cap_nhat_xem_truoc_ten_not(&mut self) {
        let chuoi = self
            .base()
            .try_get_node_as::<LineEdit>("KhungSoan/VBox/HangSoanCau/ChuoiNot_Input")
            .map(|l| l.get_text().to_string())
            .unwrap_or_default();
        let chuoi_mau = self
            .base()
            .try_get_node_as::<LineEdit>("KhungSoan/VBox/HangMauNgon/ChuoiMau_Input")
            .map(|l| l.get_text().to_string())
            .unwrap_or_default();

        let ds_not = Self::phan_tich_chuoi_not(&chuoi);
        let ds_mau = Self::phan_tich_va_can_bang_mau(&ds_not, &chuoi_mau);
        let ten_dich = crate::check_ten_not::dich_chuoi_so_thanh_ten_not(&chuoi);

        if let Some(mut input) = self
            .base_mut()
            .try_get_node_as::<LineEdit>("KhungSoan/VBox/HangSoanCau/ChuoiNot_Input")
        {
            let tooltip = if ten_dich.is_empty() {
                TranslationServer::singleton()
                    .translate("TAOTIM_NOTE_PREVIEW_HINT")
                    .to_string()
            } else {
                let template = TranslationServer::singleton()
                    .translate("TAOTIM_NOTE_NAME")
                    .to_string();
                template.replace("%s", &ten_dich)
            };
            input.set_tooltip_text(&tooltip);
        }

        // Dựng lại dải chip nốt tương tác để người dùng bấm trực tiếp gán ngón (t1..t5, p1..p5 hoặc Không tô)
        let obj = self.to_gd();
        if let Some(mut container) = self
            .base_mut()
            .try_get_node_as::<HBoxContainer>("KhungSoan/VBox/KhungGanNgon/ScrollChip/DanhSachChipNot")
        {
            let children = container.get_children();
            for mut ch in children.iter_shared() {
                container.remove_child(&ch);
                ch.queue_free();
            }

            if ds_not.is_empty() {
                let mut lbl = Label::new_alloc();
                lbl.set_text(
                    &TranslationServer::singleton()
                        .translate("TAOTIM_CHIP_HINT")
                        .to_string(),
                );
                lbl.add_theme_color_override("font_color", Color::from_rgba(0.62, 0.84, 0.98, 0.92));
                lbl.add_theme_font_size_override("font_size", 15);
                container.add_child(&lbl);
            } else {
                for (ci, cum) in ds_not.iter().enumerate() {
                    if ci > 0 {
                        let mut sep = Label::new_alloc();
                        sep.set_text("›");
                        sep.add_theme_color_override(
                            "font_color",
                            Color::from_rgba(0.45, 0.78, 0.98, 0.85),
                        );
                        sep.add_theme_font_size_override("font_size", 18);
                        container.add_child(&sep);
                    }

                    for (ni, &id_not) in cum.iter().enumerate() {
                        if ni > 0 {
                            let mut plus = Label::new_alloc();
                            plus.set_text("+");
                            plus.add_theme_color_override(
                                "font_color",
                                Color::from_rgba(0.95, 0.85, 0.35, 0.95),
                            );
                            plus.add_theme_font_size_override("font_size", 16);
                            container.add_child(&plus);
                        }

                        let ma = ds_mau
                            .get(ci)
                            .and_then(|c| c.get(ni))
                            .map(|s| s.as_str())
                            .unwrap_or("");
                        let dung_giang = crate::check_ten_not::tu_dong_xac_dinh_giang(
                            id_not, None, None, cum,
                        );
                        let ten_not = crate::check_ten_not::chuyen_id_thanh_ten(id_not, dung_giang);
                        let nhan_ngon = Self::dinh_dang_nhan_ma(ma, id_not);

                        let mut chip = Button::new_alloc();
                        chip.set_text(&format!("{} · {}", ten_not, nhan_ngon));
                        chip.set_custom_minimum_size(godot::builtin::Vector2::new(78.0, 34.0));
                        chip.set_default_cursor_shape(CursorShape::POINTING_HAND);
                        chip.add_theme_font_size_override("font_size", 15);
                        chip.set_tooltip_text(&format!(
                            "{} — Bấm để gán tay/ngón đang chọn (hoặc chọn Không tô để bỏ màu)",
                            ten_not
                        ));

                        let bg = Self::mau_nen_theo_ma(ma);
                        let bg_hover = Color::from_rgba(
                            (bg.r * 1.18).min(1.0),
                            (bg.g * 1.18).min(1.0),
                            (bg.b * 1.18).min(1.0),
                            1.0,
                        );
                        let st_normal = Self::tao_style_nut(bg, false, 8);
                        let st_hover = Self::tao_style_nut(bg_hover, true, 8);
                        chip.add_theme_stylebox_override("normal", &st_normal);
                        chip.add_theme_stylebox_override("hover", &st_hover);
                        chip.add_theme_stylebox_override("pressed", &st_hover);
                        chip.add_theme_stylebox_override("focus", &st_normal);

                        let la_vang = matches!(ma, "t4" | "p4" | "4");
                        let mau_chu = if la_vang {
                            Color::from_rgba(0.08, 0.08, 0.08, 1.0)
                        } else {
                            Color::from_rgba(1.0, 1.0, 1.0, 1.0)
                        };
                        chip.add_theme_color_override("font_color", mau_chu);
                        chip.add_theme_color_override("font_hover_color", mau_chu);

                        let cb = Callable::from_object_method(&obj, "_khi_bam_chip_not")
                            .bindv(&varray![ci as i64, ni as i64]);
                        chip.connect("pressed", &cb);
                        container.add_child(&chip);
                    }
                }
            }
        }

        self.to_mau_xem_truoc_ban_phim(&ds_not, &ds_mau);
    }

    #[func]
    pub fn them_hoac_sua_buoc(&mut self, chuoi_not: GString, ghi_chu: GString) {
        let cn = chuoi_not.to_string().trim().to_string();
        if cn.is_empty() {
            return;
        }
        let gc = ghi_chu.to_string().trim().to_string();
        let mau_tho = self
            .base()
            .try_get_node_as::<LineEdit>("KhungSoan/VBox/HangMauNgon/ChuoiMau_Input")
            .map(|l| l.get_text().to_string())
            .unwrap_or_default();
        let ds_not = Self::phan_tich_chuoi_not(&cn);
        let ds_mau = Self::phan_tich_va_can_bang_mau(&ds_not, &mau_tho);
        let mau = Self::ghep_chuoi_mau(&ds_mau);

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
            if self.cac_mau_not.len() < self.danh_sach_bai.len() {
                self.cac_mau_not.resize(self.danh_sach_bai.len(), String::new());
            }
            self.cac_mau_not[idx] = mau;
            self.set_che_do_sua(false);
        } else {
            self.danh_sach_bai.push(cn);
            if self.cac_ghi_chu.len() + 1 < self.danh_sach_bai.len() {
                self.cac_ghi_chu.resize(self.danh_sach_bai.len() - 1, String::new());
            }
            self.cac_ghi_chu.push(gc);
            if self.cac_mau_not.len() + 1 < self.danh_sach_bai.len() {
                self.cac_mau_not.resize(self.danh_sach_bai.len() - 1, String::new());
            }
            self.cac_mau_not.push(mau);
        }
        self.lam_moi_danh_sach_ui();
        self.hien_thong_bao(
            &TranslationServer::singleton().translate("TAOTIM_STEPS_UPDATED").to_string(),
            "thanh_cong",
        );
    }

    #[func]
    fn _khi_bam_them_buoc(&mut self) {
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

        self.them_hoac_sua_buoc(cn, gc);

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
        if let Some(mut l3) = self
            .base_mut()
            .try_get_node_as::<LineEdit>("KhungSoan/VBox/HangMauNgon/ChuoiMau_Input")
        {
            l3.set_text("");
        }
        self.cap_nhat_xem_truoc_ten_not();
    }

    #[func]
    fn _khi_chon_buoc(&mut self, idx: i64) {
        let i = idx as usize;
        if i < self.danh_sach_bai.len() {
            let cn = self.danh_sach_bai[i].clone();
            let gc = self.cac_ghi_chu.get(i).cloned().unwrap_or_default();
            let mau = self.cac_mau_not.get(i).cloned().unwrap_or_default();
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
            if let Some(mut l3) = self
                .base_mut()
                .try_get_node_as::<LineEdit>("KhungSoan/VBox/HangMauNgon/ChuoiMau_Input")
            {
                l3.set_text(&mau);
            }
            self.cap_nhat_xem_truoc_ten_not();
        }
    }

    #[func]
    pub fn cap_nhat_buoc_dang_chon(&mut self) {
        self.set_che_do_sua(true);
        self._khi_bam_them_buoc();
    }

    #[func]
    pub fn xoa_buoc_dang_chon(&mut self) {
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
                if i < self.cac_mau_not.len() {
                    self.cac_mau_not.remove(i);
                }
                self.set_che_do_sua(false);
                self.lam_moi_danh_sach_ui();
                self.hien_thong_bao(
                    &TranslationServer::singleton().translate("TAOTIM_STEP_DELETED").to_string(),
                    "thanh_cong",
                );
            }
        }
    }

    #[func]
    pub fn lam_moi_danh_sach_ui(&mut self) {
        let danh_sach_bai = self.danh_sach_bai.clone();
        let cac_ghi_chu = self.cac_ghi_chu.clone();
        let cac_mau_not = self.cac_mau_not.clone();
        if let Some(mut list) = self
            .base_mut()
            .try_get_node_as::<ItemList>("KhungSoan/VBox/DanhSachCau")
        {
            list.clear();
            for (i, cn) in danh_sach_bai.iter().enumerate() {
                let gc = cac_ghi_chu.get(i).map(|s| s.as_str()).unwrap_or("");
                let mau = cac_mau_not.get(i).map(|s| s.as_str()).unwrap_or("");
                let ten_not = crate::check_ten_not::dich_chuoi_so_thanh_ten_not(cn);
                let phan_mau = if mau.trim().is_empty() {
                    "  |  — Không tô".to_string()
                } else {
                    format!("  |  ✋ {}", mau.to_ascii_uppercase())
                };
                list.add_item(&format!(
                    "Bước {}:  [{}]  ➔  🎵 {}{}   —   Gợi ý: {}",
                    i + 1,
                    cn,
                    ten_not,
                    phan_mau,
                    gc
                ));
            }
        }
    }

    // ==================== NGHE THỬ ====================
    fn huy_phat_thu(&self) {
        self.phat_am_the_he.fetch_add(1, Ordering::SeqCst);
    }

    fn phat_chuoi_not(&self, mut ban_phim: Gd<BanPhimMidi>, chuoi: &str, chuoi_mau: &str) {
        let cac_buoc = Self::phan_tich_chuoi_not(chuoi);
        if cac_buoc.is_empty() {
            return;
        }
        let ds_mau = Self::phan_tich_va_can_bang_mau(&cac_buoc, chuoi_mau);

        {
            let mut bp = ban_phim.bind_mut();
            bp.dung_to_tat_ca_phim();
            for (ci, hop_am) in cac_buoc.iter().enumerate() {
                for (ni, &so_phim) in hop_am.iter().enumerate() {
                    if let Some(ma) = ds_mau.get(ci).and_then(|c| c.get(ni)) {
                        if let Some(mau_to) = BanTay::lay_mau_ngon_tu_ma(ma) {
                            bp.to_phim(so_phim, mau_to);
                        }
                    }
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
    pub fn nghe_thu_buoc_hien_tai(&mut self) {
        let mut chuoi = self
            .base()
            .try_get_node_as::<LineEdit>("KhungSoan/VBox/HangSoanCau/ChuoiNot_Input")
            .map(|l| l.get_text().to_string())
            .unwrap_or_default();
        let mut chuoi_mau = self
            .base()
            .try_get_node_as::<LineEdit>("KhungSoan/VBox/HangMauNgon/ChuoiMau_Input")
            .map(|l| l.get_text().to_string())
            .unwrap_or_default();

        if chuoi.trim().is_empty() && self.vi_tri_dang_sua >= 0 {
            if let Some(c) = self.danh_sach_bai.get(self.vi_tri_dang_sua as usize) {
                chuoi = c.clone();
                chuoi_mau = self
                    .cac_mau_not
                    .get(self.vi_tri_dang_sua as usize)
                    .cloned()
                    .unwrap_or_default();
            }
        }
        if let Some(bp) = self.base().try_get_node_as::<BanPhimMidi>("MIDI/BanPhimPiano") {
            self.phat_chuoi_not(bp, &chuoi, &chuoi_mau);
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
        let hien_thi_ban_tay = self
            .base()
            .try_get_node_as::<CheckButton>("KhungSoan/VBox/HangSoanCau/HienBanTay_Check")
            .map(|c| c.is_pressed())
            .unwrap_or(true);
        let data = NgheTimNotJson {
            ten_bai_hoc: self.get_ten_bai_hoc().to_string().trim().to_string(),
            nguoi_tao: self.get_nguoi_tao().to_string().trim().to_string(),
            danh_sach_bai: self.danh_sach_bai.clone(),
            cac_ghi_chu: self.cac_ghi_chu.clone(),
            cac_mau_not: self.cac_mau_not.clone(),
            hien_thi_ban_tay,
        };
        let ket_qua = luu_file_nghe_tim_json(&path_str, &data);
        let la_file_tam = path_str.starts_with("user://temp_");
        if ket_qua && !la_file_tam {
            self.bai_hoc_mo = Some(path_str);
        }
        if !la_file_tam || !ket_qua {
            let thong_bao = if ket_qua {
                TranslationServer::singleton().translate("TAOTIM_SAVE_SUCCESS").to_string()
            } else {
                TranslationServer::singleton().translate("TAOTIM_SAVE_ERROR").to_string()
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
            self.cac_mau_not = data.cac_mau_not;
            if self.cac_ghi_chu.len() < self.danh_sach_bai.len() {
                self.cac_ghi_chu.resize(self.danh_sach_bai.len(), String::new());
            }
            if self.cac_mau_not.len() < self.danh_sach_bai.len() {
                self.cac_mau_not.resize(self.danh_sach_bai.len(), String::new());
            }
            if let Some(mut chk) = self
                .base_mut()
                .try_get_node_as::<CheckButton>("KhungSoan/VBox/HangSoanCau/HienBanTay_Check")
            {
                chk.set_pressed(data.hien_thi_ban_tay);
            }
            self.set_che_do_sua(false);
            self.lam_moi_danh_sach_ui();
            self.hien_thong_bao(
                &TranslationServer::singleton().translate("TAOTIM_OPEN_SUCCESS").to_string(),
                "thanh_cong",
            );
            return true;
        }
        self.hien_thong_bao(
            &TranslationServer::singleton().translate("TAOTIM_OPEN_ERROR").to_string(),
            "loi",
        );
        false
    }

    #[func]
    pub fn choi_thu_bai_hoc(&mut self) {
        self.huy_phat_thu();
        if self.danh_sach_bai.is_empty() {
            self._khi_bam_them_buoc();
        }
        if self.danh_sach_bai.is_empty() {
            self.hien_thong_bao(
                &TranslationServer::singleton().translate("TAOTIM_TEST_REQUIRES_STEP").to_string(),
                "canh_bao",
            );
            return;
        }
        let temp_path = GString::from("user://temp_tim_not_test.json");
        self.luu_bai_hoc_json(temp_path.clone());

        let scene_mau = load::<PackedScene>("res://scene/phanchoi/HocTimNot.tscn");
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
            d.set_current_dir(&GString::from(format!(
                "{}bai_hoc/tim_not",
                crate::ham_phu::lay_duong_dan_goc()
            )));

            let id_ngau_nhien = SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs();

            let ten_file_moi = if ten_bai.is_empty() {
                format!("tim_not_{}.json", id_ngau_nhien)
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
            .mo_chon(GString::from("tim_not"), GString::from("mo_tim_not"));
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
impl IControl for TaoTimNot {
    fn init(base: Base<Control>) -> Self {
        Self {
            base,
            ten_bai_hoc: GString::new(),
            nguoi_tao: GString::from("timekp"),
            che_do_sua: false,
            vi_tri_dang_sua: -1,
            danh_sach_bai: Vec::new(),
            cac_ghi_chu: Vec::new(),
            cac_mau_not: Vec::new(),
            ma_ngon_dang_chon: String::from("p1"),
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
        if let Some(mut input_mau) = self
            .base_mut()
            .try_get_node_as::<LineEdit>("KhungSoan/VBox/HangMauNgon/ChuoiMau_Input")
        {
            input_mau.connect(
                "text_changed",
                &Callable::from_object_method(&obj, "_khi_doi_chuoi_mau"),
            );
        }

        // Kết nối bảng chọn nhanh tay/ngón (Không tô, T5..T1, P1..P5)
        let nut_ngon: [(&str, &str); 11] = [
            ("BtnKhongTo", ""),
            ("BtnT5", "t5"),
            ("BtnT4", "t4"),
            ("BtnT3", "t3"),
            ("BtnT2", "t2"),
            ("BtnT1", "t1"),
            ("BtnP1", "p1"),
            ("BtnP2", "p2"),
            ("BtnP3", "p3"),
            ("BtnP4", "p4"),
            ("BtnP5", "p5"),
        ];
        for (ten_nut, ma) in nut_ngon {
            let path = format!("KhungSoan/VBox/HangMauNgon/{}", ten_nut);
            if let Some(mut btn) = self.base_mut().try_get_node_as::<Button>(&path) {
                let cb = Callable::from_object_method(&obj, "chon_co_ngon")
                    .bindv(&varray![GString::from(ma)]);
                btn.connect("pressed", &cb);
            }
        }
        if let Some(mut b) = self
            .base_mut()
            .try_get_node_as::<Button>("KhungSoan/VBox/HangMauNgon/GanTatCa_Btn")
        {
            b.connect(
                "pressed",
                &Callable::from_object_method(&obj, "gan_ngon_cho_toan_bo_chuoi"),
            );
        }
        if let Some(mut b) = self
            .base_mut()
            .try_get_node_as::<Button>("KhungSoan/VBox/HangMauNgon/XoaMau_Btn")
        {
            b.connect(
                "pressed",
                &Callable::from_object_method(&obj, "xoa_tat_ca_mau_chuoi"),
            );
        }
        self.cap_nhat_giao_dien_bang_chon_ngon();
        self.cap_nhat_xem_truoc_ten_not();
        if let Some(mut bp) = self.base_mut().try_get_node_as::<BanPhimMidi>("MIDI/BanPhimPiano") {
            bp.connect("phim_vua_duoc_bam", &Callable::from_object_method(&obj, "_khi_bam_midi"));
            bp.connect("phim_vua_duoc_nha", &Callable::from_object_method(&obj, "_khi_nha_midi"));
        }
        if let Some(mut b) = self.base_mut().try_get_node_as::<Button>("ThanhTren/HBox/NgheThu_Btn") {
            b.connect("pressed", &Callable::from_object_method(&obj, "nghe_thu_buoc_hien_tai"));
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
            b.connect("pressed", &Callable::from_object_method(&obj, "_khi_bam_them_buoc"));
        }
        if let Some(mut b) = self
            .base_mut()
            .try_get_node_as::<Button>("KhungSoan/VBox/HangGhiChu/CapNhatCau_Btn")
        {
            b.connect("pressed", &Callable::from_object_method(&obj, "cap_nhat_buoc_dang_chon"));
        }
        if let Some(mut b) = self
            .base_mut()
            .try_get_node_as::<Button>("KhungSoan/VBox/HangGhiChu/XoaCau_Btn")
        {
            b.connect("pressed", &Callable::from_object_method(&obj, "xoa_buoc_dang_chon"));
        }
        if let Some(mut list) = self
            .base_mut()
            .try_get_node_as::<ItemList>("KhungSoan/VBox/DanhSachCau")
        {
            list.connect("item_selected", &Callable::from_object_method(&obj, "_khi_chon_buoc"));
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
            self.xoa_buoc_dang_chon();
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
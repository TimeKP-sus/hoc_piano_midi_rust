use godot::builtin::GString;
use godot::classes::{ AudioStreamPlayer2D, Control, IControl, Label };
use godot::global::godot_print;
use godot::obj::{ Gd, GdMut, WithBaseField };
use godot::{ obj::Base, prelude::{ GodotClass, godot_api } };
use crate::check_ten_not::chuyen_id_thanh_ten;
use crate::doc_sheet_json::{ doc_file_json, tien_xu_ly_khuong, xac_dinh_giang_tai_vi_tri };
use crate::du_lieu_nguoi_dung::CaiDatGameJson;
use crate::khuong_nhac::KhuongNhac;
use crate::not_nhac::NotNhac;

const TOC_DO_GOC: f32 = 100.0;

#[derive(GodotClass)]
#[class(init, base = Control)]
pub struct QuanLySheet {
    #[base]
    base: Base<Control>,
    thoi_gian: f32,
    #[export]
    da_dung: bool,

    ten_bai_hat: String,
    tac_gia: String,
    nguoi_tao_sheet: String,
    loai_vach_nhip: String,
    #[export]
    duong_dan_sheet: GString,
    do_tre_phim: f32,
    #[export]
    toc_do: f32,
    pub bpm: f32,
    pub bpm_goc: f32,
    pub nhip_bat_dau_luyen_tap: f32,
    pub duong_dan_nhac: String,
    pub duong_dan_loi: String,
    pub do_tre_nhac_ms: f32,
    pub do_tre_loi_ms: f32,
    #[export]
    cho_phep_cho: bool,
    #[export]
    hien_thi_ten_khac: bool,
    #[export]
    cho_phep_to_mau_phim: bool,
    #[export]
    cho_phep_ban_tay: bool,
    dang_luyen_tap_mode: bool,

    #[export]
    thoi_gian_label: Option<Gd<Label>>,
    #[export]
    hien_thi_thoi_gian: bool,

    khuong_1: Option<Gd<KhuongNhac>>,
    khuong_2: Option<Gd<KhuongNhac>>,
    thoi_gian_cho: f32,

    // Lưu lại thời điểm kết thúc luyện tập
    thoi_gian_ket_thuc_luyen_tap: Option<f32>,

    da_ket_thuc: bool,
    so_khuong_nhac_het_not: i32,
    dang_cho_phim: bool,

    am_thanh_nhip: Option<Gd<AudioStreamPlayer2D>>,
    nhip_nguyen_truoc: i32,
    cho_phep_am_thanh_nhip: bool,

    mien_not_k1: i32,
    mien_not_k2: i32,

    #[export]
    mien_k1_label: Option<Gd<Label>>,
    #[export]
    mien_k2_label: Option<Gd<Label>>,
    #[export]
    nhip_k1_label: Option<Gd<Label>>,
    #[export]
    nhip_k2_label: Option<Gd<Label>>,
}

#[godot_api]
impl QuanLySheet {
    #[signal]
    fn bai_hat_ket_thuc();

    #[func]
    pub fn bat_tat_to_mau_phim(&mut self, bat: bool) {
        self.cho_phep_to_mau_phim = bat && self.dang_luyen_tap_mode;
    }

    #[func]
    pub fn bat_tat_ban_tay(&mut self, bat: bool) {
        self.cho_phep_ban_tay = bat && self.dang_luyen_tap_mode;
    }

    #[func]
    pub fn get_duong_dan_nhac(&self) -> GString {
        GString::from(&self.duong_dan_nhac)
    }

    #[func]
    pub fn get_duong_dan_loi(&self) -> GString {
        GString::from(&self.duong_dan_loi)
    }

    #[func]
    pub fn get_do_tre_nhac_ms(&self) -> f32 {
        self.do_tre_nhac_ms
    }

    #[func]
    pub fn get_do_tre_loi_ms(&self) -> f32 {
        self.do_tre_loi_ms
    }

    #[func]
    pub fn get_nhip_bat_dau_luyen_tap(&self) -> f32 {
        self.nhip_bat_dau_luyen_tap
    }

    #[func]
    pub fn get_bpm_goc(&self) -> f32 {
        if self.bpm_goc > 0.0 { self.bpm_goc } else { self.bpm }
    }

    #[func]
    pub fn dang_bi_dung(&self) -> bool {
        self.da_dung || self.dang_cho_phim
    }

    /// Trả về true khi bài nhạc đang chạy (không bị tạm dừng bởi menu và chưa kết thúc).
    pub fn dang_choi_sheet(&self) -> bool {
        !self.da_dung && !self.da_ket_thuc
    }

    /// Kiểm tra xem trên 2 khuông có nốt chưa đánh nào đang nằm trong vùng đánh không.
    pub fn co_not_trong_vung(&self) -> bool {
        if let Some(k1) = self.khuong_1.as_ref() {
            if k1.bind().co_not_trong_vung() {
                return true;
            }
        }
        if let Some(k2) = self.khuong_2.as_ref() {
            if k2.bind().co_not_trong_vung() {
                return true;
            }
        }
        false
    }

    #[func]
    pub fn bat_tat_cho_phep_xoa_not(&mut self, bat: bool) {
        if let Some(khuong) = self.khuong_1.as_mut() {
            khuong.bind_mut().set_cho_phep_xoa_not(bat);
        }
        if let Some(khuong) = self.khuong_2.as_mut() {
            khuong.bind_mut().set_cho_phep_xoa_not(bat);
        }
    }
    #[func]
    pub fn bat_tat_am_thanh_nhip(&mut self, bat: bool) {
        self.cho_phep_am_thanh_nhip = bat;
        if !bat {
            if let Some(am_thanh) = self.am_thanh_nhip.as_mut() {
                am_thanh.stop();
            }
        }
    }
    #[func]
    pub fn set_che_do_luyen_tap(&mut self, la_luyen_tap: bool) {
        self.dang_luyen_tap_mode = la_luyen_tap;
        if !la_luyen_tap {
            self.bat_tat_hien_thi_ten_khac(false);
            self.bat_tat_to_mau_phim(false);
            self.bat_tat_ban_tay(false);
        }
    }

    #[func]
    pub fn bat_tat_hien_thi_ten_khac(&mut self, bat: bool) {
        // Chỉ cho phép bật khi đang ở chế độ tập luyện
        let cho_phep: bool = bat && self.dang_luyen_tap_mode;
        self.hien_thi_ten_khac = cho_phep;

        if let Some(khuong) = self.khuong_1.as_mut() {
            khuong.bind_mut().dat_hien_thi_ten_khac(cho_phep);
        }
        if let Some(khuong) = self.khuong_2.as_mut() {
            khuong.bind_mut().dat_hien_thi_ten_khac(cho_phep);
        }
    }

    #[func]
    pub fn get_tong_so_not_sheet(&self) -> i32 {
        let mut tong_so_not = 0;
        if let Some(khuong) = self.khuong_1.as_ref() {
            tong_so_not += khuong.bind().get_tong_so_not();
        }
        if let Some(khuong) = self.khuong_2.as_ref() {
            tong_so_not += khuong.bind().get_tong_so_not();
        }
        tong_so_not
    }

    #[func]
    pub fn get_ten_bai_hat(&self) -> GString {
        self.ten_bai_hat.clone().into()
    }

    #[func]
    pub fn get_tac_gia(&self) -> GString {
        self.tac_gia.clone().into()
    }

    #[func]
    pub fn get_nguoi_tao_sheet(&self) -> GString {
        self.nguoi_tao_sheet.clone().into()
    }

    #[func]
    pub fn get_tat_ca_not_tren_sheet(&mut self) -> Vec<Gd<NotNhac>> {
        let mut ds_not: Vec<Gd<NotNhac>> = Vec::new();
        if let Some(khuong) = self.khuong_1.as_mut() {
            ds_not.extend(khuong.bind_mut().get_tat_ca_not());
        }
        if let Some(khuong) = self.khuong_2.as_mut() {
            ds_not.extend(khuong.bind_mut().get_tat_ca_not());
        }
        ds_not
    }
    // pub fn get_toc_do(&self) -> f32 {
    //     self.toc_do
    // }

    #[func]
    pub fn get_thoi_gian(&self) -> f32 {
        self.thoi_gian
    }

    #[func]
    pub fn get_danh_sach_not_trong_area(&mut self) -> Vec<Gd<NotNhac>> {
        let mut danh_sach_phim_trong_area = Vec::new();
        if let Some(khuong) = self.khuong_1.as_mut() {
            danh_sach_phim_trong_area.extend(khuong.bind_mut().get_cac_not_trong_area());
        }
        if let Some(khuong) = self.khuong_2.as_mut() {
            danh_sach_phim_trong_area.extend(khuong.bind_mut().get_cac_not_trong_area());
        }
        danh_sach_phim_trong_area
    }

    pub fn co_not_dang_cho(&self) -> bool {
        if let Some(k1) = self.khuong_1.as_ref() {
            if k1.bind().co_not_dang_cho() {
                return true;
            }
        }
        if let Some(k2) = self.khuong_2.as_ref() {
            if k2.bind().co_not_dang_cho() {
                return true;
            }
        }
        false
    }

    /// Tìm và đánh nốt sớm nhất khớp `so_phim` trên cả 2 khuông (zero-allocation).
    /// Trả về `Some((vi_tri_x, chieu_dai_duoi))` nếu trúng.
    pub fn xu_ly_bam_phim_sheet(&mut self, so_phim: i32) -> Option<(f32, f32)> {
        let dang_cho = self.cho_phep_cho && (self.dang_cho_phim || self.co_not_dang_cho());
        let cand_k1: Option<(usize, f32, f32)> = self
            .khuong_1
            .as_ref()
            .and_then(|k| k.bind().xem_not_som_nhat_trong_vung(so_phim, dang_cho));
        let cand_k2: Option<(usize, f32, f32)> = self
            .khuong_2
            .as_ref()
            .and_then(|k| k.bind().xem_not_som_nhat_trong_vung(so_phim, dang_cho));

        match (cand_k1, cand_k2) {
            (Some((idx1, x1, d1)), Some((idx2, x2, d2))) => {
                if x1 <= x2 {
                    if let Some(k1) = self.khuong_1.as_mut() {
                        k1.bind_mut().xac_nhan_danh_not_tai(idx1);
                    }
                    Some((x1, d1))
                } else {
                    if let Some(k2) = self.khuong_2.as_mut() {
                        k2.bind_mut().xac_nhan_danh_not_tai(idx2);
                    }
                    Some((x2, d2))
                }
            }
            (Some((idx1, x1, d1)), None) => {
                if let Some(k1) = self.khuong_1.as_mut() {
                    k1.bind_mut().xac_nhan_danh_not_tai(idx1);
                }
                Some((x1, d1))
            }
            (None, Some((idx2, x2, d2))) => {
                if let Some(k2) = self.khuong_2.as_mut() {
                    k2.bind_mut().xac_nhan_danh_not_tai(idx2);
                }
                Some((x2, d2))
            }
            (None, None) => None,
        }
    }

    /// Tìm và nhả nốt đang giữ sớm nhất khớp `so_phim` trên cả 2 khuông (zero-allocation).
    pub fn xu_ly_nha_phim_sheet(&mut self, so_phim: i32) -> Option<(f32, f32)> {
        let cand_k1: Option<(usize, f32, f32)> = self
            .khuong_1
            .as_ref()
            .and_then(|k| k.bind().xem_not_dang_giu(so_phim));
        let cand_k2: Option<(usize, f32, f32)> = self
            .khuong_2
            .as_ref()
            .and_then(|k| k.bind().xem_not_dang_giu(so_phim));

        match (cand_k1, cand_k2) {
            (Some((idx1, x1, d1)), Some((idx2, x2, d2))) => {
                if x1 <= x2 {
                    if let Some(k1) = self.khuong_1.as_mut() {
                        k1.bind_mut().xac_nhan_nha_not_tai(idx1);
                    }
                    Some((x1, d1))
                } else {
                    if let Some(k2) = self.khuong_2.as_mut() {
                        k2.bind_mut().xac_nhan_nha_not_tai(idx2);
                    }
                    Some((x2, d2))
                }
            }
            (Some((idx1, x1, d1)), None) => {
                if let Some(k1) = self.khuong_1.as_mut() {
                    k1.bind_mut().xac_nhan_nha_not_tai(idx1);
                }
                Some((x1, d1))
            }
            (None, Some((idx2, x2, d2))) => {
                if let Some(k2) = self.khuong_2.as_mut() {
                    k2.bind_mut().xac_nhan_nha_not_tai(idx2);
                }
                Some((x2, d2))
            }
            (None, None) => None,
        }
    }

    pub fn tim_mau_not_con_lai_trong_vung(&self, id_not: i32) -> Option<String> {
        if let Some(k1) = self.khuong_1.as_ref() {
            if let Some(mau) = k1.bind().tim_mau_not_con_lai_trong_vung(id_not) {
                return Some(mau);
            }
        }
        if let Some(k2) = self.khuong_2.as_ref() {
            if let Some(mau) = k2.bind().tim_mau_not_con_lai_trong_vung(id_not) {
                return Some(mau);
            }
        }
        None
    }

    pub fn lay_cac_not_to_mau_trong_vung(&self) -> Vec<(i32, String)> {
        let mut ds: Vec<(i32, String)> = Vec::new();
        if let Some(k1) = self.khuong_1.as_ref() {
            k1.bind().thu_thap_not_to_mau_trong_vung(&mut ds);
        }
        if let Some(k2) = self.khuong_2.as_ref() {
            k2.bind().thu_thap_not_to_mau_trong_vung(&mut ds);
        }
        ds
    }

    pub fn lay_cac_not_theo_khuong_trong_vung(&self) -> (Vec<(i32, String)>, Vec<(i32, String)>) {
        let mut ds_k1: Vec<(i32, String)> = Vec::new();
        let mut ds_k2: Vec<(i32, String)> = Vec::new();
        if let Some(k1) = self.khuong_1.as_ref() {
            k1.bind().thu_thap_not_to_mau_trong_vung(&mut ds_k1);
        }
        if let Some(k2) = self.khuong_2.as_ref() {
            k2.bind().thu_thap_not_to_mau_trong_vung(&mut ds_k2);
        }
        (ds_k1, ds_k2)
    }

    #[func]
    pub fn kiem_tra_ket_thuc(&mut self) {
        self.so_khuong_nhac_het_not += 1;
        if self.so_khuong_nhac_het_not >= 2 && !self.da_ket_thuc {
            self.da_ket_thuc = true;
            self.base_mut().set_process(false);
            self.base_mut().emit_signal("bai_hat_ket_thuc", &[]);
            self.so_khuong_nhac_het_not = 0;
        }
    }

    #[func]
    pub fn ket_thuc_som(&mut self) {
        if self.da_ket_thuc {
            return;
        }
        self.da_ket_thuc = true;
        self.da_dung = true;
        self.dang_cho_phim = false;
        self.base_mut().set_process(false);
        self.base_mut().emit_signal("bai_hat_ket_thuc", &[]);
    }
    pub fn cat_nhat_nhip_label(&mut self, nhip_k: impl AsRef<str>) {
        let nhip_hien_thi: &str = match nhip_k.as_ref() {
            "4/4" => "4\n4",
            "3/4" => "3\n4",
            "3/8" => "3\n8",
            "2/4" => "2\n4",
            "6/8" => "6\n8",
            _ => "4\n4",
        };
        if let Some(label) = self.nhip_k1_label.as_mut() {
            label.set_text(nhip_hien_thi);
        }
        if let Some(label) = self.nhip_k2_label.as_mut() {
            label.set_text(nhip_hien_thi);
        }
    }
    #[func]
    pub fn set_do_tre_phim_ms(&mut self, do_tre_ms: f32) {
        self.do_tre_phim = do_tre_ms / 1000.0;
    }
    #[func]
    pub fn khoi_tao_sheet(
        &mut self,
        duong_dan: GString,
        khuong_chon: GString,
        phan_thoi_gian: GString
    ) {
        self.duong_dan_sheet = duong_dan.clone().into();
        let cai_dat: CaiDatGameJson = CaiDatGameJson::doc_cai_dat();
        self.toc_do = TOC_DO_GOC * cai_dat.toc_do_choi;
        self.do_tre_phim = cai_dat.do_tre_phim_ms / 1000.0; // Đổi ms sang giây
        if self.duong_dan_sheet.is_empty() {
            godot_print!("Lỗi: Chưa thiết lập 'duong_dan_sheet'!");
            return;
        }

        let mut khuong_str = khuong_chon.to_string();
        if khuong_str.is_empty() {
            khuong_str = String::from("12");
        }

        self.da_ket_thuc = false;
        self.so_khuong_nhac_het_not = 0;
        self.dang_cho_phim = false;

        if let Some(k1) = self.khuong_1.as_mut() {
            k1.bind_mut().xoa_tat_ca_not();
        }
        if let Some(k2) = self.khuong_2.as_mut() {
            k2.bind_mut().xoa_tat_ca_not();
        }

        let duong_dan_str = self.duong_dan_sheet.to_string();
        godot_print!("Đang đọc file sheet từ: {}", duong_dan_str);
        if let Some(bai_hat) = doc_file_json(&duong_dan_str) {
            self.ten_bai_hat = bai_hat.ten_bai_hat;
            self.tac_gia = bai_hat.tac_gia;
            self.nguoi_tao_sheet = bai_hat.nguoi_tao_sheet;
            self.loai_vach_nhip = bai_hat.loai_vach_nhip;
            let vach_nhip_tmp = self.loai_vach_nhip.clone();
            self.cat_nhat_nhip_label(&vach_nhip_tmp);
            let bpm_hop_le = if bai_hat.bpm > 0.0 { bai_hat.bpm } else { 80.0 };
            self.bpm = bpm_hop_le;
            self.bpm_goc = bpm_hop_le;
            self.duong_dan_nhac = bai_hat.duong_dan_nhac;
            self.duong_dan_loi = bai_hat.duong_dan_loi;
            self.do_tre_nhac_ms = bai_hat.do_tre_nhac_ms;
            self.do_tre_loi_ms = bai_hat.do_tre_loi_ms;
            let khoang_cach_nhip: f32 = self.toc_do;

            let nhip_moi_o = match self.loai_vach_nhip.as_str() {
                "4/4" => 8,
                "3/4" => 6,
                "3/8" => 6,
                "2/4" => 4,
                "6/8" => 12,
                _ => 8,
            };

            let mut nhip_bat_dau: f32 = 0.0;
            let mut nhip_ket_thuc: f32 = f32::MAX;
            self.thoi_gian_ket_thuc_luyen_tap = None;

            let chuoi_tg: String = phan_thoi_gian.to_string();
            let dang_luyen_tap: bool = !chuoi_tg.is_empty() || self.cho_phep_cho || self.dang_luyen_tap_mode;
            self.dang_luyen_tap_mode = dang_luyen_tap;
            let cho_hien_ten_khac: bool = self.hien_thi_ten_khac && self.dang_luyen_tap_mode;

            if dang_luyen_tap {
                let cac_phan: Vec<&str> = chuoi_tg.split('-').collect();
                if cac_phan.len() == 2 {
                    if let Ok(bat_dau) = cac_phan[0].trim().parse::<f32>() {
                        nhip_bat_dau = bat_dau;
                    }
                    if let Ok(ket_thuc) = cac_phan[1].trim().parse::<f32>() {
                        nhip_ket_thuc = ket_thuc;
                        self.thoi_gian_ket_thuc_luyen_tap = Some(ket_thuc - nhip_bat_dau);
                    }
                }
            }
            self.nhip_bat_dau_luyen_tap = nhip_bat_dau;

            let (mien_k1_moi, ds_not_k1) = tien_xu_ly_khuong(
                bai_hat.khuong_1,
                bai_hat.mien_not_bat_dau_k1,
                dang_luyen_tap,
                nhip_bat_dau,
                nhip_ket_thuc
            );
            let (mien_k2_moi, ds_not_k2) = tien_xu_ly_khuong(
                bai_hat.khuong_2,
                bai_hat.mien_not_bat_dau_k2,
                dang_luyen_tap,
                nhip_bat_dau,
                nhip_ket_thuc
            );

            self.mien_not_k1 = mien_k1_moi;
            self.mien_not_k2 = mien_k2_moi;
            self.cap_nhat_hien_thi_mien(self.mien_not_k1, self.mien_not_k2);

            // Sinh nốt cho Khuông 1
            if khuong_str.contains('1') {
                if let Some(mut khuong) = self.khuong_1.clone() {
                    let mut k_bind: GdMut<'_, KhuongNhac> = khuong.bind_mut();
                    k_bind.nhip_moi_o = nhip_moi_o;
                    if ds_not_k1.is_empty() {
                        k_bind.het_not_trong_khuong();
                    } else {
                        let mut mien_hien_tai_k1 = self.mien_not_k1;
                        for i in 0..ds_not_k1.len() {
                            let not = &ds_not_k1[i];
                            let dung_giang: bool = xac_dinh_giang_tai_vi_tri(
                                &ds_not_k1,
                                i
                            );

                            k_bind.tao_not(
                                not.id_not,
                                not.mau_not.clone(),
                                not.nhip_dich,
                                not.nhip_giu,
                                not.chuyen_not,
                                mien_hien_tai_k1,
                                khoang_cach_nhip,
                                dung_giang,
                                not.ten_khac.clone(),
                                cho_hien_ten_khac,
                            );

                            if not.id_not == 100 {
                                mien_hien_tai_k1 += not.chuyen_not;
                            }
                        }
                    }
                }
            } else if let Some(mut khuong) = self.khuong_1.clone() {
                khuong.bind_mut().het_not_trong_khuong();
            }

            // Sinh nốt cho Khuông 2
            if khuong_str.contains('2') {
                if let Some(mut khuong) = self.khuong_2.clone() {
                    let mut k_bind = khuong.bind_mut();
                    k_bind.nhip_moi_o = nhip_moi_o;
                    if ds_not_k2.is_empty() {
                        k_bind.het_not_trong_khuong();
                    } else {
                        let mut mien_hien_tai_k2: i32 = self.mien_not_k2;
                        for i in 0..ds_not_k2.len() {
                            let not: &crate::doc_sheet_json::NotNhacJson = &ds_not_k2[i];

                            let dung_giang: bool = xac_dinh_giang_tai_vi_tri(
                                &ds_not_k2,
                                i
                            );

                            k_bind.tao_not(
                                not.id_not,
                                not.mau_not.clone(),
                                not.nhip_dich,
                                not.nhip_giu,
                                not.chuyen_not,
                                mien_hien_tai_k2,
                                khoang_cach_nhip,
                                dung_giang,
                                not.ten_khac.clone(),
                                cho_hien_ten_khac,
                            );

                            if not.id_not == 100 {
                                mien_hien_tai_k2 += not.chuyen_not;
                            }
                        }
                    }
                }
            } else if let Some(mut khuong) = self.khuong_2.clone() {
                khuong.bind_mut().het_not_trong_khuong();
            }

            let nhip_khoi_diem: f32 = (self.thoi_gian * self.bpm) / 60.0;
            self.nhip_nguyen_truoc = nhip_khoi_diem.floor() as i32;
        } else {
            godot_print!("Lỗi: Không thể phân tích file JSON tại {}", duong_dan.to_string());
        }
    }

    #[func]
    pub fn thay_doi_mien_k1(&mut self, gia_tri_chuyen: i32) {
        self.mien_not_k1 += gia_tri_chuyen;
        self.cap_nhat_hien_thi_mien(self.mien_not_k1, self.mien_not_k2);
    }

    #[func]
    pub fn thay_doi_mien_k2(&mut self, gia_tri_chuyen: i32) {
        self.mien_not_k2 += gia_tri_chuyen;
        self.cap_nhat_hien_thi_mien(self.mien_not_k1, self.mien_not_k2);
    }

    pub fn chuyen_doi_ten_mien(so: i32) -> String {
        let dau: &str = chuyen_id_thanh_ten(so, false);
        let hang_dau: i32 = crate::check_ten_not::id_sang_hang_phim_trang(so, false);
        let id_cuoi: i32 = crate::check_ten_not::hang_phim_trang_sang_id(hang_dau + 16);
        let cuoi: &str = chuyen_id_thanh_ten(id_cuoi, false);
        format!("{} - {}", dau, cuoi)
    }
    pub fn cap_nhat_hien_thi_mien(&mut self, mien_1: i32, mien_2: i32) {
        if let Some(label) = self.mien_k1_label.as_mut() {
            label.set_text(&Self::chuyen_doi_ten_mien(mien_1));
        }
        if let Some(label) = self.mien_k2_label.as_mut() {
            label.set_text(&Self::chuyen_doi_ten_mien(mien_2));
        }
    }
    #[func]
    pub fn dat_mien_cho_tao_sheet(&mut self, mien_1: i32, mien_2: i32) {
        self.mien_not_k1 = mien_1;
        self.mien_not_k2 = mien_2;
        self.cap_nhat_hien_thi_mien(self.mien_not_k1, self.mien_not_k2);
    }
    #[func]
    fn phat_am_thanh_nhip(&mut self, phach_hien_tai: i32) {
        if !self.cho_phep_am_thanh_nhip {
            return;
        }

        let nhip_moi_o: i32 = match self.loai_vach_nhip.as_str() {
            "4/4" => 4,
            "3/4" => 3,
            "2/4" => 2,
            "3/8" => 3,
            "6/8" => 6,
            _ => 4,
        };

        if let Some(am_thanh) = self.am_thanh_nhip.as_mut() {
            let la_phach_manh: bool = phach_hien_tai.rem_euclid(nhip_moi_o) == 0;

            if la_phach_manh {
                am_thanh.set_pitch_scale(1.5); // Âm thanh cao hơn cho phách mạnh (Ting!)
                am_thanh.set_volume_db(0.0);
            } else {
                am_thanh.set_pitch_scale(1.0); // Âm thanh thấp hơn cho phách nhẹ (Tóc)
                am_thanh.set_volume_db(-5.0);  // Giảm âm lượng phách nhẹ xuống 1 chút
            }

            // Ép dừng âm thanh cũ nếu đang phát lỡ dở và phát lại ngay lập tức để không bị đục âm
            am_thanh.stop();
            am_thanh.play();
        }
    }
}

#[godot_api]
impl IControl for QuanLySheet {
    fn ready(&mut self) {
        self.so_khuong_nhac_het_not = 0;
        self.khuong_1 = self.base().try_get_node_as::<KhuongNhac>("K1");
        self.khuong_2 = self.base().try_get_node_as::<KhuongNhac>("K2");

        self.thoi_gian_cho = 10.0;
        self.thoi_gian = 0.0 - self.thoi_gian_cho;
        let bpm_hien_tai: f32 = if self.bpm > 0.0 { self.bpm } else { 80.0 };
        let nhip_khoi_diem: f32 = (self.thoi_gian * bpm_hien_tai) / 60.0;
        self.nhip_nguyen_truoc = nhip_khoi_diem.floor() as i32;

        self.am_thanh_nhip = self.base().try_get_node_as::<AudioStreamPlayer2D>("nhip_trong");
    }

    fn process(&mut self, delta: f64) {
        if self.da_dung {
            return;
        }

        if self.cho_phep_cho {
            self.dang_cho_phim = self.co_not_dang_cho();
            if self.dang_cho_phim {
                return;
            }
        } else {
            self.dang_cho_phim = false;
        }

        self.thoi_gian += delta as f32;
        let nhip_hien_tai: f32 = (self.thoi_gian * self.bpm) / 60.0;
        let nhip_nguyen_ht: i32 = nhip_hien_tai.floor() as i32;

        if nhip_nguyen_ht > self.nhip_nguyen_truoc {
            self.phat_am_thanh_nhip(nhip_nguyen_ht);
            self.nhip_nguyen_truoc = nhip_nguyen_ht;
        }

        if let Some(ket_thuc_da_dich) = self.thoi_gian_ket_thuc_luyen_tap {
            if nhip_hien_tai > ket_thuc_da_dich + 1.5 && !self.da_ket_thuc {
                self.da_ket_thuc = true;
                self.base_mut().set_process(false);
                self.base_mut().emit_signal("bai_hat_ket_thuc", &[]);
                return;
            }
        }

        if self.hien_thi_thoi_gian {
            self.thoi_gian_label.as_mut().map(|label| {
                label.set_text(&format!("{:.2}", self.thoi_gian + self.thoi_gian_cho));
            });
        }

        let khoang_cach_nhip: f32 = self.toc_do;
        let thoi_gian_hieu_dung: f32 = self.thoi_gian + self.do_tre_phim;
        let nhip_cho_khuong: f32 = (thoi_gian_hieu_dung * self.bpm) / 60.0;

        let cho_phep_cho = self.cho_phep_cho;
        if let Some(khuong) = self.khuong_1.as_mut() {
            let mut k = khuong.bind_mut();
            k.set_che_do_cho(cho_phep_cho);
            k.xu_ly_di_chuyen_not(nhip_cho_khuong, khoang_cach_nhip);
        }
        if let Some(khuong) = self.khuong_2.as_mut() {
            let mut k = khuong.bind_mut();
            k.set_che_do_cho(cho_phep_cho);
            k.xu_ly_di_chuyen_not(nhip_cho_khuong, khoang_cach_nhip);
        }
    }
}

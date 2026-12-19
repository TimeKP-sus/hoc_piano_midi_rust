use godot::builtin::{ Callable, Color, GString };
use godot::classes::{ Button, CheckButton, Control, FileAccess, IControl, Label };
use godot::global::godot_print;
use godot::obj::{ Gd, WithBaseField };
use godot::{ obj::Base, prelude::{ GodotClass, ToGodot, godot_api } };
use serde::Deserialize;
use std::collections::HashSet;

use crate::ban_phim_midi::BanPhimMidi;
use crate::ban_tay::BanTay;
use crate::check_ten_not::chuyen_id_thanh_ten;
use crate::du_lieu_lich_su::DuLieuLichSu;
use crate::hop_am::HopAm;

fn bool_true_tim_not() -> bool {
    true
}

#[derive(Deserialize, Debug)]
pub struct BaiTimJson {
    pub ten_bai_hoc: String,
    pub nguoi_tao: String,
    pub danh_sach_bai: Vec<String>,
    pub cac_ghi_chu: Option<Vec<String>>,
    #[serde(default, alias = "cac_ngon_tay")]
    pub cac_mau_not: Vec<String>,
    #[serde(default = "bool_true_tim_not")]
    pub hien_thi_ban_tay: bool,
}

#[derive(GodotClass)]
#[class(init, base = Control)]
pub struct HocTimNot {
    #[base]
    base: Base<Control>,
    #[export]
    duong_dan_bai_hoc: GString,

    #[export]
    pub cho_phep_to_mau_goi_y: bool, // Biến bật/tắt tính năng gợi ý
    #[export]
    pub cho_phep_huong_dan_dat_tay: bool,
    #[export]
    pub che_do_choi_thu: bool,

    ten_bai_hoc: GString,
    nguoi_tao: GString,
    cac_bai_tim: Vec<String>,
    cac_ghi_chu: Vec<String>,
    cac_mau_not: Vec<String>,

    dang_o_bai_so: usize,

    muc_tieu_hien_tai: Vec<Vec<i32>>,
    muc_tieu_mau_hien_tai: Vec<Vec<String>>,
    vi_tri_dang_danh: usize,
    phim_da_doan_dung: Vec<i32>,

    diem: i32,
    diem_ky_luc: i32,
    so_lan_dung: i32,
    so_lan_sai: i32,

    ban_phim_midi: Option<Gd<BanPhimMidi>>,
    ban_tay_node: Option<Gd<BanTay>>,
    diem_label: Option<Gd<Label>>,
    ghi_chu_label: Option<Gd<Label>>,
    phien_bai: u64,
    luot_hop_am: u64,
    da_bao_sai_luot_nay: bool,
}

const CUA_SO_HOP_AM_GIAY: f64 = 0.28;

#[godot_api]
impl HocTimNot {
    #[signal]
    fn xong_het_bai();

    #[func]
    pub fn get_diem(&self) -> i32 {
        self.diem
    }
    #[func]
    pub fn get_ten_bai_hoc(&self) -> GString {
        self.ten_bai_hoc.clone()
    }
    #[func]
    pub fn get_nguoi_tao(&self) -> GString {
        self.nguoi_tao.clone()
    }
    #[func]
    pub fn get_diem_cu(&self) -> i32 {
        self.diem_ky_luc
    }
    #[func]
    pub fn get_so_lan_dung(&self) -> i32 {
        self.so_lan_dung
    }
    #[func]
    pub fn get_so_lan_sai(&self) -> i32 {
        self.so_lan_sai
    }

    // ================= TÍNH NĂNG TÔ MÀU GỢI Ý =================
    #[func]
    pub fn set_cho_phep_to_mau(&mut self, trang_thai: bool) {
        self.cho_phep_to_mau_goi_y = trang_thai;
        if trang_thai {
            self.to_mau_muc_tieu_hien_tai();
        } else {
            self.xoa_mau_tat_ca_muc_tieu();
        }
    }

    #[func]
    pub fn xoa_mau_tat_ca_muc_tieu(&mut self) {
        if let Some(ban_phim) = &mut self.ban_phim_midi {
            for hop_am in &self.muc_tieu_hien_tai {
                for &id_phim in hop_am {
                    ban_phim.bind_mut().dung_to_phim(id_phim);
                }
            }
        }
    }

    #[func]
    pub fn bat_tat_huong_dan_dat_tay(&mut self, bat: bool) {
        self.cho_phep_huong_dan_dat_tay = bat;
        if let Some(mut chk) = self.base().try_get_node_as::<CheckButton>("NutMenu/Menu/huong_dan_dat_tay") {
            chk.set_pressed_no_signal(bat);
        }
        if let Some(mut chk_midi) = self.base().try_get_node_as::<CheckButton>("MIDI/PanelCaiDatDan/VBox/CheckHienBanTay") {
            chk_midi.set_pressed_no_signal(bat);
        }
        if let Some(bt) = self.ban_tay_node.as_mut() {
            bt.bind_mut().bat_tat_ban_tay(bat);
        }
        if bat {
            self.cap_nhat_ban_tay_muc_tieu_hien_tai();
        }
    }

    fn lay_ma_ngon_tai(&self, vi_tri: usize, chi_so_trong_hop_am: usize) -> Option<&str> {
        self.muc_tieu_mau_hien_tai
            .get(vi_tri)
            .and_then(|v| v.get(chi_so_trong_hop_am))
            .map(|s| s.trim())
            .filter(|s| {
                !s.is_empty()
                    && *s != "-"
                    && *s != "0"
                    && !s.eq_ignore_ascii_case("none")
                    && !s.eq_ignore_ascii_case("khong")
            })
    }

    /// Trả về `Some(Color)` nếu nốt có gán tay/ngón (`t1..t5`, `p1..p5`, `1..5`).
    /// Trả về `None` nếu không có thông tin ngón -> KHÔNG tô màu phím.
    fn lay_mau_hien_thi_cho_not(&self, vi_tri: usize, chi_so_trong_hop_am: usize) -> Option<Color> {
        let ma = self.lay_ma_ngon_tai(vi_tri, chi_so_trong_hop_am)?;
        BanTay::lay_mau_ngon_tu_ma(ma)
    }

    fn cap_nhat_ban_tay_muc_tieu_hien_tai(&mut self) {
        if let Some(bt) = self.ban_tay_node.as_mut() {
            bt.bind_mut().xoa_tat_ca_goi_y();
        }
        if !self.cho_phep_huong_dan_dat_tay || self.vi_tri_dang_danh >= self.muc_tieu_hien_tai.len() {
            return;
        }
        let muc_tieu = self.muc_tieu_hien_tai[self.vi_tri_dang_danh].clone();
        let muc_tieu_mau = self
            .muc_tieu_mau_hien_tai
            .get(self.vi_tri_dang_danh)
            .cloned()
            .unwrap_or_default();

        if let Some(bt) = self.ban_tay_node.as_mut() {
            let mut bt_bind = bt.bind_mut();
            for (idx, id_phim) in muc_tieu.into_iter().enumerate() {
                if self.phim_da_doan_dung.contains(&id_phim) {
                    continue;
                }
                if let Some(ma_ngon) = muc_tieu_mau.get(idx) {
                    if let Some((la_tay_phai, ngon_idx)) = BanTay::phan_tich_ma_ngon(ma_ngon, id_phim) {
                        bt_bind.hien_thi_ngon_cho_phim(la_tay_phai, ngon_idx, id_phim);
                    }
                }
            }
        }
    }

    #[func]
    pub fn to_mau_muc_tieu_hien_tai(&mut self) {
        if self.vi_tri_dang_danh >= self.muc_tieu_hien_tai.len() {
            return;
        }

        if self.ban_phim_midi.is_none() {
            if let Some(ban_phim) = self.base().try_get_node_as::<BanPhimMidi>("MIDI/BanPhimPiano") {
                self.ban_phim_midi = Some(ban_phim);
            } else {
                godot_print!(
                    "LỖI TÔ MÀU: Không tìm thấy 'MIDI/BanPhimPiano'. Kiểm tra lại tên Node!"
                );
                return;
            }
        }

        if self.cho_phep_to_mau_goi_y {
            let muc_tieu = self.muc_tieu_hien_tai[self.vi_tri_dang_danh].clone();
            let vi_tri = self.vi_tri_dang_danh;
            let ds_mau: Vec<(i32, Option<Color>)> = muc_tieu
                .iter()
                .enumerate()
                .filter(|(_, id_phim)| !self.phim_da_doan_dung.contains(id_phim))
                .map(|(i, &id_phim)| (id_phim, self.lay_mau_hien_thi_cho_not(vi_tri, i)))
                .collect();

            if let Some(ban_phim) = &mut self.ban_phim_midi {
                let mut bp_bind = ban_phim.bind_mut();
                for (id_phim, mau_opt) in ds_mau {
                    if let Some(mau) = mau_opt {
                        bp_bind.to_phim(id_phim, mau);
                    } else {
                        bp_bind.dung_to_phim(id_phim);
                    }
                }
            }
        }

        self.cap_nhat_ban_tay_muc_tieu_hien_tai();
    }

    // ==========================================================

    #[func]
    pub fn chay_bai_tim(&mut self) {
        if self.dang_o_bai_so >= self.cac_bai_tim.len() {
            return;
        }

        let chuoi_cau_hoi = self.cac_bai_tim[self.dang_o_bai_so].clone();
        let chuoi_mau = self
            .cac_mau_not
            .get(self.dang_o_bai_so)
            .cloned()
            .unwrap_or_default();

        self.xoa_mau_tat_ca_muc_tieu();
        if let Some(bt) = self.ban_tay_node.as_mut() {
            bt.bind_mut().xoa_tat_ca_goi_y();
        }
        self.muc_tieu_hien_tai.clear();
        self.muc_tieu_mau_hien_tai.clear();

        let cac_cum_mau: Vec<&str> = chuoi_mau.split_whitespace().collect();
        for (cum_idx, cum_str) in chuoi_cau_hoi.split_whitespace().enumerate() {
            let mut hop_am = Vec::new();
            for id_str in cum_str.split('_') {
                if let Ok(id) = id_str.parse::<i32>() {
                    hop_am.push(id);
                }
            }
            if !hop_am.is_empty() {
                let mau_cum: Vec<String> = cac_cum_mau
                    .get(cum_idx)
                    .map(|s| s.split('_').map(|m| m.trim().to_string()).collect())
                    .unwrap_or_default();
                self.muc_tieu_hien_tai.push(hop_am);
                self.muc_tieu_mau_hien_tai.push(mau_cum);
            }
        }

        self.vi_tri_dang_danh = 0;
        self.phim_da_doan_dung.clear();
        self.luot_hop_am = self.luot_hop_am.wrapping_add(1);
        self.da_bao_sai_luot_nay = false;
        self.base_mut().call("xoa_cac_not_tim", &[]);

        let mut noi_dung_ghi_chu = String::new();
        if self.dang_o_bai_so < self.cac_ghi_chu.len() {
            noi_dung_ghi_chu = self.cac_ghi_chu[self.dang_o_bai_so].clone();
        }
        if let Some(label) = self.ghi_chu_label.as_mut() {
            label.set_text(&noi_dung_ghi_chu);
        }

        let muc_tieu_hien_tai = self.muc_tieu_hien_tai.clone();
        for hop_am in muc_tieu_hien_tai {
            let chuoi_id = hop_am
                .iter()
                .map(|id| id.to_string())
                .collect::<Vec<String>>()
                .join("_");
            self.base_mut().call("them_not_tim", &[chuoi_id.to_variant()]);
        }
        self.base_mut().call_deferred("to_mau_muc_tieu_hien_tai", &[]);
    }

    #[func]
    pub fn cap_nhat_diem(&mut self) {
        if let Some(label) = self.diem_label.as_mut() {
            label.set_text(&format!("{}", self.diem));
        }
    }

    fn bao_sai_muc_tieu_hien_tai(&mut self) {
        self.so_lan_sai += 1;
        self.diem = (self.diem - 5).max(0);
        let vi_tri_dang_danh = self.vi_tri_dang_danh as i32;
        self.base_mut().call("hien_thi_not_tim_sai", &[vi_tri_dang_danh.to_variant()]);
        self.cap_nhat_diem();
    }

    #[func]
    pub fn kiem_tra_tre_hop_am(&mut self, phien: i64, bai_so: i64, vi_tri: i64, luot: i64) {
        if phien as u64 != self.phien_bai
            || bai_so as usize != self.dang_o_bai_so
            || vi_tri as usize != self.vi_tri_dang_danh
            || luot as u64 != self.luot_hop_am
        {
            return;
        }
        if self.vi_tri_dang_danh >= self.muc_tieu_hien_tai.len() {
            return;
        }
        let muc_tieu_hop_am = &self.muc_tieu_hien_tai[self.vi_tri_dang_danh];
        if muc_tieu_hop_am.len() <= 1 || self.phim_da_doan_dung.is_empty() {
            return;
        }
        // Người chơi bấm riêng lẻ 1 phần của hợp âm mà không bấm đủ các phím còn lại trong cửa sổ đồng thời
        if !self.da_bao_sai_luot_nay {
            self.bao_sai_muc_tieu_hien_tai();
        }
        self.phim_da_doan_dung.clear();
        self.luot_hop_am = self.luot_hop_am.wrapping_add(1);
        self.da_bao_sai_luot_nay = false;
        self.to_mau_muc_tieu_hien_tai();
    }

    #[func]
    pub fn kiem_tra_phim(&mut self, so_phim: i32) {
        if self.vi_tri_dang_danh >= self.muc_tieu_hien_tai.len() {
            return;
        }

        let muc_tieu_hop_am = self.muc_tieu_hien_tai[self.vi_tri_dang_danh].clone();

        if self.phim_da_doan_dung.is_empty() {
            self.luot_hop_am = self.luot_hop_am.wrapping_add(1);
            self.da_bao_sai_luot_nay = false;
        }

        // 1. Lưu phím vừa bấm vào danh sách đang giữ (Dù đúng hay sai)
        if !self.phim_da_doan_dung.contains(&so_phim) {
            self.phim_da_doan_dung.push(so_phim);
        }

        // 2. Xử lý phản hồi (Đúng/Sai)
        if muc_tieu_hop_am.contains(&so_phim) {
            // Tắt màu gợi ý và ẩn ngón tay của nốt vừa đánh
            if self.cho_phep_to_mau_goi_y {
                if let Some(ban_phim) = &mut self.ban_phim_midi {
                    ban_phim.bind_mut().dung_to_phim(so_phim);
                }
            }
            if let Some(bt) = self.ban_tay_node.as_mut() {
                bt.bind_mut().an_ngon_theo_phim(so_phim);
            }
        } else if !self.da_bao_sai_luot_nay {
            // Bấm nốt ngoài hợp âm -> Báo SAI ngay
            self.da_bao_sai_luot_nay = true;
            self.bao_sai_muc_tieu_hien_tai();
        }

        // 3. KIỂM TRA ĐIỀU KIỆN THẮNG
        let hoan_thanh =
            self.phim_da_doan_dung.len() == muc_tieu_hop_am.len() &&
            muc_tieu_hop_am.iter().all(|phim| self.phim_da_doan_dung.contains(phim));

        if hoan_thanh {
            self.hoan_thanh_muc_tieu();
            return;
        }

        // 4. Với hợp âm (>= 2 nốt): nếu chỉ bấm riêng 1 phím mà không bấm đủ hợp âm đồng thời -> hẹn giờ báo sai
        if muc_tieu_hop_am.len() > 1 && self.phim_da_doan_dung.len() == 1 && !self.da_bao_sai_luot_nay {
            let phien = self.phien_bai as i64;
            let bai_so = self.dang_o_bai_so as i64;
            let vi_tri = self.vi_tri_dang_danh as i64;
            let luot = self.luot_hop_am as i64;
            let callable = self
                .base()
                .callable("kiem_tra_tre_hop_am")
                .bindv(&godot::builtin::varray![phien, bai_so, vi_tri, luot]);
            if let Some(mut tree) = self.base().get_tree() {
                if let Some(mut timer) = tree.create_timer(CUA_SO_HOP_AM_GIAY) {
                    timer.connect("timeout", &callable);
                }
            }
        }
    }

    #[func]
    pub fn xu_ly_phim_nha(&mut self, so_phim: i32) {
        if self.vi_tri_dang_danh >= self.muc_tieu_hien_tai.len() {
            return;
        }

        let dang_giu_phim_nay = self.phim_da_doan_dung.contains(&so_phim);
        if !dang_giu_phim_nay {
            return;
        }

        // 1. Xóa phím vừa nhả khỏi danh sách đang giữ
        self.phim_da_doan_dung.retain(|&x| x != so_phim);

        let muc_tieu_hop_am = self.muc_tieu_hien_tai[self.vi_tri_dang_danh].clone();

        // 2. Nếu nhả ra 1 phím nằm trong mục tiêu, tô màu lại (nếu có gán ngón) và hiện lại ngón tay để gợi ý
        if let Some(chi_so_phim) = muc_tieu_hop_am.iter().position(|&id| id == so_phim) {
            if self.cho_phep_to_mau_goi_y {
                if let Some(mau) = self.lay_mau_hien_thi_cho_not(self.vi_tri_dang_danh, chi_so_phim) {
                    if let Some(ban_phim) = &mut self.ban_phim_midi {
                        ban_phim.bind_mut().to_phim(so_phim, mau);
                    }
                }
            }
            if self.cho_phep_huong_dan_dat_tay {
                let ma_ngon_opt = self
                    .lay_ma_ngon_tai(self.vi_tri_dang_danh, chi_so_phim)
                    .map(|s| s.to_string());
                if let Some(ma_ngon) = ma_ngon_opt {
                    if let Some((la_tay_phai, ngon_idx)) = BanTay::phan_tich_ma_ngon(&ma_ngon, so_phim) {
                        if let Some(bt) = self.ban_tay_node.as_mut() {
                            bt.bind_mut().hien_thi_ngon_cho_phim(la_tay_phai, ngon_idx, so_phim);
                        }
                    }
                }
            }
        }

        // 3. Kiểm tra lại điều kiện thắng (Phòng trường hợp đang giữ nốt sai rồi nhả nốt sai ra)
        let hoan_thanh =
            self.phim_da_doan_dung.len() == muc_tieu_hop_am.len() &&
            muc_tieu_hop_am.iter().all(|phim| self.phim_da_doan_dung.contains(phim));

        if hoan_thanh {
            self.hoan_thanh_muc_tieu();
            return;
        }

        // 4. Nếu mục tiêu là hợp âm (>= 2 nốt) mà người chơi bấm riêng lẻ rồi nhả ra khi chưa đủ hợp âm -> Báo SAI ngay
        if muc_tieu_hop_am.len() > 1 && muc_tieu_hop_am.contains(&so_phim) && !self.da_bao_sai_luot_nay {
            self.da_bao_sai_luot_nay = true;
            self.bao_sai_muc_tieu_hien_tai();
        }

        if self.phim_da_doan_dung.is_empty() {
            self.luot_hop_am = self.luot_hop_am.wrapping_add(1);
            self.da_bao_sai_luot_nay = false;
        }
    }

    // Hàm phụ trợ nội bộ xử lý chuyển bài/chuyển hợp âm
    fn hoan_thanh_muc_tieu(&mut self) {
        let muc_tieu_hop_am = self.muc_tieu_hien_tai[self.vi_tri_dang_danh].clone();

        self.so_lan_dung += 1;
        self.diem += 50 * (muc_tieu_hop_am.len() as i32); // 50 điểm/nốt cho Tìm Nốt

        let vi_tri_dang_danh = self.vi_tri_dang_danh as i32;
        self.base_mut().call("hien_thi_not_tim_dung", &[vi_tri_dang_danh.to_variant()]);

        self.vi_tri_dang_danh += 1;
        self.phim_da_doan_dung.clear(); // Xóa trắng để chuẩn bị cho nốt/hợp âm tiếp theo
        self.luot_hop_am = self.luot_hop_am.wrapping_add(1);
        self.da_bao_sai_luot_nay = false;

        if self.vi_tri_dang_danh >= self.muc_tieu_hien_tai.len() {
            let phien = self.phien_bai as i64;
            let callable = self
                .base()
                .callable("chuyen_bai_theo_phien")
                .bindv(&godot::builtin::varray![phien]);
            if let Some(mut tree) = self.base().get_tree() {
                if let Some(mut timer) = tree.create_timer(1.0) {
                    timer.connect("timeout", &callable);
                }
            }
        } else {
            // Chuyển sang cụm nốt tiếp theo, bật màu gợi ý
            self.to_mau_muc_tieu_hien_tai();
        }
        self.cap_nhat_diem();
    }

    #[func]
    pub fn chuyen_doi_id_thanh_ten(&self, chuoi_id: GString) -> GString {
        // Giữ nguyên như cũ...
        let chuoi_rust = chuoi_id.to_string();
        let mut tap_hop_phim = HashSet::new();
        let mut danh_sach_id = Vec::new();
        for id_str in chuoi_rust.split('_') {
            if let Ok(id) = id_str.parse::<i32>() {
                tap_hop_phim.insert(id);
                danh_sach_id.push(id);
            }
        }
        if tap_hop_phim.len() >= 2 {
            let ten_hop_am = HopAm::kiem_tra(&tap_hop_phim);
            if !ten_hop_am.is_empty() {
                return GString::from(format!("[center]{}[/center]", ten_hop_am));
            }
        }
        let mut ket_qua = Vec::new();
        for id in danh_sach_id {
            let ten = chuyen_id_thanh_ten(id, false);
            if let Some((last_idx, last_ch)) = ten.char_indices().next_back() {
                if last_idx > 0 && last_ch.is_ascii_digit() {
                    let phan_chu = &ten[..last_idx];
                    let phan_so = &ten[last_idx..];
                    ket_qua.push(format!("{}[font_size=80]{}[/font_size]", phan_chu, phan_so));
                } else {
                    ket_qua.push(ten.to_string());
                }
            }
        }
        GString::from(format!("[center]{}[/center]", ket_qua.join(" ")))
    }

    #[func]
    pub fn lay_thong_tin_bai_hoc(&mut self, duong_dan: GString) {
        let json_string = FileAccess::get_file_as_string(&duong_dan);
        if let Ok(du_lieu) = serde_json::from_str::<BaiTimJson>(&json_string.to_string()) {
            self.ten_bai_hoc = GString::from(du_lieu.ten_bai_hoc);
            self.nguoi_tao = GString::from(du_lieu.nguoi_tao);
            self.cac_bai_tim = du_lieu.danh_sach_bai;
            self.cac_mau_not = du_lieu.cac_mau_not;
            self.cho_phep_huong_dan_dat_tay = du_lieu.hien_thi_ban_tay;
            if let Some(ghi_chu) = du_lieu.cac_ghi_chu {
                self.cac_ghi_chu = ghi_chu;
            } else {
                self.cac_ghi_chu = Vec::new();
            }
        }
    }

    #[func]
    pub fn khoi_dong_bai_hoc(&mut self) {
        self.xoa_mau_tat_ca_muc_tieu();
        self.phien_bai = self.phien_bai.wrapping_add(1);
        self.dang_o_bai_so = 0;
        self.diem = 0;
        self.so_lan_dung = 0;
        self.so_lan_sai = 0;
        self.ban_phim_midi = self.base().try_get_node_as::<BanPhimMidi>("MIDI/BanPhimPiano");
        self.ban_tay_node = self.base().try_get_node_as::<BanTay>("BanTay");
        self.diem_label = self.base().try_get_node_as::<Label>("diem");
        self.ghi_chu_label = self.base().try_get_node_as::<Label>("ghi_chu");

        if let Some(bt) = self.ban_tay_node.as_mut() {
            bt.bind_mut().bat_tat_ban_tay(self.cho_phep_huong_dan_dat_tay);
            bt.bind_mut().xoa_tat_ca_goi_y();
        }

        let call_dat_tay = self.base().callable("bat_tat_huong_dan_dat_tay");
        if let Some(mut chk) = self.base().try_get_node_as::<CheckButton>("NutMenu/Menu/huong_dan_dat_tay") {
            chk.set_pressed_no_signal(self.cho_phep_huong_dan_dat_tay);
            if !chk.is_connected("toggled", &call_dat_tay) {
                chk.connect("toggled", &call_dat_tay);
            }
        }
        if let Some(mut chk_midi) = self.base().try_get_node_as::<CheckButton>("MIDI/PanelCaiDatDan/VBox/CheckHienBanTay") {
            chk_midi.set_pressed_no_signal(self.cho_phep_huong_dan_dat_tay);
        }

        let btn_thoat_opt = self
            .base()
            .try_get_node_as::<Button>("NutMenu/Menu/thoat_choi_thu")
            .or_else(|| self.base().try_get_node_as::<Button>("thoat_choi_thu"));
        if let Some(mut btn_thoat) = btn_thoat_opt {
            btn_thoat.set_visible(self.che_do_choi_thu);
            let callable_thoat: Callable = self.base().callable("thoat_choi_thu");
            if !btn_thoat.is_connected("button_down", &callable_thoat) {
                btn_thoat.connect("button_down", &callable_thoat);
            }
        }

        if let Some(mut btn_quay_lai) = self.base().try_get_node_as::<Button>("NutMenu/Menu/quay_lai") {
            btn_quay_lai.set_visible(!self.che_do_choi_thu);
        }

        let path: GString = self.duong_dan_bai_hoc.clone();
        if !path.is_empty() {
            if !self.che_do_choi_thu {
                let ls = DuLieuLichSu::doc_lich_su();
                if let Some(kq) = ls.lay_ket_qua("tim_not", &path.to_string()) {
                    self.diem_ky_luc = kq.diem_cao_nhat;
                } else {
                    self.diem_ky_luc = 0;
                }
            } else {
                self.diem_ky_luc = 0;
            }

            self.lay_thong_tin_bai_hoc(path);
            self.bat_tat_huong_dan_dat_tay(self.cho_phep_huong_dan_dat_tay);
            if let Some(mut label) = self.base().try_get_node_as::<Label>("ten_bai_hoc") {
                label.set_text(&format!("{}", self.ten_bai_hoc));
            }
            self.chay_bai_tim();
        }
    }
    #[func]
    pub fn lay_ti_le_hoan_thanh(&self) -> f32 {
        let tong = self.so_lan_dung + self.so_lan_sai;
        if tong <= 0 {
            return 0.0;
        }
        (((self.so_lan_dung as f32) / (tong as f32)) * 100.0).clamp(0.0, 100.0)
    }

    pub fn luu_ket_qua_tim_not(&self) {
        if self.duong_dan_bai_hoc.is_empty() || self.che_do_choi_thu {
            return;
        }
        let ti_le: f32 = self.lay_ti_le_hoan_thanh();
        let hang: &str = DuLieuLichSu::tinh_hang(ti_le);
        let mut ls: DuLieuLichSu = DuLieuLichSu::doc_lich_su();
        ls.cap_nhat_ket_qua("tim_not", &self.duong_dan_bai_hoc.to_string(), self.diem, ti_le, hang);
    }

    #[func]
    pub fn chuyen_bai_theo_phien(&mut self, phien: i64) {
        if phien as u64 != self.phien_bai {
            return;
        }
        self.chuyen_bai();
    }

    #[func]
    pub fn chuyen_bai(&mut self) {
        self.dang_o_bai_so += 1;

        if self.dang_o_bai_so >= self.cac_bai_tim.len() {
            self.xoa_mau_tat_ca_muc_tieu();
            if let Some(bt) = self.ban_tay_node.as_mut() {
                bt.bind_mut().xoa_tat_ca_goi_y();
            }
            self.luu_ket_qua_tim_not();
            self.base_mut().emit_signal("xong_het_bai", &[]);
            return;
        }
        self.chay_bai_tim();
    }

    #[func]
    pub fn thoat_choi_thu(&mut self) {
        self.xoa_mau_tat_ca_muc_tieu();
        if let Some(bt) = self.ban_tay_node.as_mut() {
            bt.bind_mut().xoa_tat_ca_goi_y();
        }
        self.base_mut().queue_free();
    }
}

#[godot_api]
impl IControl for HocTimNot {
    fn exit_tree(&mut self) {
        self.xoa_mau_tat_ca_muc_tieu();
        if let Some(bt) = self.ban_tay_node.as_mut() {
            bt.bind_mut().xoa_tat_ca_goi_y();
        }
    }
}

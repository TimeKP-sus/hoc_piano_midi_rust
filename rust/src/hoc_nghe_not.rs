use godot::builtin::{ Callable, GString };
use godot::classes::{ Button, Control, FileAccess, IControl, Label, TranslationServer };
use godot::global::godot_print;
use godot::obj::{ Gd, WithBaseField };
use godot::{ obj::Base, prelude::{ GodotClass, ToGodot, godot_api } };
use serde::Deserialize;
use std::collections::HashSet;
use std::sync::Arc;
use std::sync::atomic::{ AtomicU64, Ordering };
use std::thread;
use std::time::Duration;

use crate::ban_phim_midi::BanPhimMidi;
use crate::check_ten_not::chuyen_id_thanh_ten;
use crate::du_lieu_lich_su::DuLieuLichSu;
use crate::hop_am::HopAm;
use crate::sf2_read;

#[derive(Deserialize, Debug)]
pub struct BaiNgheJson {
    pub ten_bai_hoc: String,
    pub nguoi_tao: String,
    pub danh_sach_bai: Vec<String>,
    pub cac_ghi_chu: Option<Vec<String>>,
}

#[derive(GodotClass)]
#[class(init, base = Control)]
pub struct HocNgheNot {
    #[base]
    base: Base<Control>,
    #[export]
    duong_dan_bai_hoc: GString,

    ten_bai_hoc: GString,
    nguoi_tao: GString,
    cac_bai_nghe: Vec<String>,
    cac_ghi_chu: Vec<String>,

    #[export]
    pub che_do_choi_thu: bool,

    dang_o_bai_so: usize,

    muc_tieu_hien_tai: Vec<Vec<i32>>,
    vi_tri_dang_danh: usize,
    phim_da_doan_dung: Vec<i32>,

    diem: i32,
    diem_ky_luc: i32,
    so_lan_dung: i32,
    so_lan_sai: i32,
    so_lan_nghe: i32,
    so_lan_doan: i32,

    nghe_lai_button: Option<Gd<Button>>,
    ban_phim_midi: Option<Gd<BanPhimMidi>>,
    diem_label: Option<Gd<Label>>,
    ghi_chu_label: Option<Gd<Label>>,
    phat_am_the_he: Arc<AtomicU64>,
    phien_bai: u64,
    luot_hop_am: u64,
    da_bao_sai_luot_nay: bool,
}

const CUA_SO_HOP_AM_NGHE_GIAY: f64 = 0.28;

#[godot_api]
impl HocNgheNot {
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
    pub fn get_so_lan_nghe(&self) -> i32 {
        self.so_lan_nghe
    }
    #[func]
    pub fn get_so_lan_sai(&self) -> i32 {
        self.so_lan_sai
    }
    #[func]
    pub fn get_so_lan_doan(&self) -> i32 {
        self.so_lan_doan
    }
    #[func]
    pub fn get_so_lan_dung(&self) -> i32 {
        self.so_lan_dung
    }
    #[func]
    pub fn get_diem_cu(&self) -> i32 {
        self.diem_ky_luc
    }

    #[func]
    pub fn huy_phat_am_thanh(&self) {
        self.phat_am_the_he.fetch_add(1, Ordering::SeqCst);
    }

    #[func]
    pub fn chay_bai_nghe(&mut self) {
        self.huy_phat_am_thanh();
        if self.dang_o_bai_so >= self.cac_bai_nghe.len() {
            return;
        }

        let chuoi_cau_hoi = self.cac_bai_nghe[self.dang_o_bai_so].clone();

        // Quét mảng mục tiêu (Cắt theo dấu _)
        self.muc_tieu_hien_tai.clear();
        for cum_str in chuoi_cau_hoi.split_whitespace() {
            let mut hop_am = Vec::new();
            for id_str in cum_str.split('_') {
                if let Ok(id) = id_str.parse::<i32>() {
                    hop_am.push(id);
                }
            }
            if !hop_am.is_empty() {
                self.muc_tieu_hien_tai.push(hop_am);
            }
        }

        self.vi_tri_dang_danh = 0;
        self.phim_da_doan_dung.clear();
        self.luot_hop_am = self.luot_hop_am.wrapping_add(1);
        self.da_bao_sai_luot_nay = false;

        self.base_mut().call("xoa_cac_not_doan", &[]);

        let noi_dung_ghi_chu = self.cac_ghi_chu.get(self.dang_o_bai_so).cloned().unwrap_or_default();
        if let Some(label) = self.ghi_chu_label.as_mut() {
            if !noi_dung_ghi_chu.trim().is_empty() {
                label.set_text(&noi_dung_ghi_chu);
            } else {
                label.set_text(
                    &TranslationServer::singleton()
                        .translate("HOCNGHE_INSTRUCTION")
                        .to_string(),
                );
            }
        }

        let muc_tieu_hien_tai = self.muc_tieu_hien_tai.clone();
        for hop_am in muc_tieu_hien_tai {
            // Ép thành chuỗi "36_40_43" để truyền qua GDScript
            let chuoi_id = hop_am
                .iter()
                .map(|id| id.to_string())
                .collect::<Vec<String>>()
                .join("_");
            self.base_mut().call("them_not_doan", &[chuoi_id.to_variant()]);
        }

        self.phat_am_thanh_noi_bo();
    }

    #[func]
    pub fn phat_chuoi_am_thanh(&mut self) {
        self.so_lan_nghe += 1;
        self.diem = (self.diem - 5).max(0);
        self.cap_nhat_diem();
        self.phat_am_thanh_noi_bo();
    }

    fn phat_am_thanh_noi_bo(&mut self) {
        let chuoi_can_phat: Vec<Vec<i32>> = self.muc_tieu_hien_tai.clone();
        if chuoi_can_phat.is_empty() {
            return;
        }

        let the_he_counter = Arc::clone(&self.phat_am_the_he);
        let the_he_hien_tai = the_he_counter.fetch_add(1, Ordering::SeqCst) + 1;

        thread::spawn(move || {
            for hop_am in chuoi_can_phat {
                if the_he_counter.load(Ordering::SeqCst) != the_he_hien_tai {
                    break;
                }

                // Bật tất cả nốt cùng lúc
                for &id_not in &hop_am {
                    sf2_read::bat_not_nhac(id_not + 24, 100);
                }

                // Ngủ theo lát 25ms để hủy luồng cũ gần như tức thì
                let mut bi_huy = false;
                for _ in 0..24 {
                    if the_he_counter.load(Ordering::SeqCst) != the_he_hien_tai {
                        bi_huy = true;
                        break;
                    }
                    thread::sleep(Duration::from_millis(25));
                }

                // Luôn tắt các nốt đã bật trước khi tiếp tục hoặc thoát
                for &id_not in &hop_am {
                    sf2_read::tat_not_nhac(id_not + 24);
                }

                if bi_huy {
                    break;
                }

                for _ in 0..8 {
                    if the_he_counter.load(Ordering::SeqCst) != the_he_hien_tai {
                        return;
                    }
                    thread::sleep(Duration::from_millis(25));
                }
            }
        });
    }

    #[func]
    pub fn cap_nhat_diem(&mut self) {
        if let Some(label) = self.diem_label.as_mut() {
            label.set_text(&format!("{}", self.diem));
        }
    }

    fn bao_sai_muc_tieu_hien_tai(&mut self) {
        self.so_lan_sai += 1;
        self.so_lan_doan += 1;
        self.diem = (self.diem - 10).max(0);
        let vi_tri_dang_danh = self.vi_tri_dang_danh as i32;
        self.base_mut().call("hien_thi_not_doan_sai", &[vi_tri_dang_danh.to_variant()]);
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
        if !self.da_bao_sai_luot_nay {
            self.bao_sai_muc_tieu_hien_tai();
        }
        self.phim_da_doan_dung.clear();
        self.luot_hop_am = self.luot_hop_am.wrapping_add(1);
        self.da_bao_sai_luot_nay = false;
    }

    #[func]
    pub fn kiem_tra_phim(&mut self, so_phim: i32) {
        if self.vi_tri_dang_danh >= self.muc_tieu_hien_tai.len() { return; }

        let muc_tieu_hop_am = self.muc_tieu_hien_tai[self.vi_tri_dang_danh].clone();

        if self.phim_da_doan_dung.is_empty() {
            self.luot_hop_am = self.luot_hop_am.wrapping_add(1);
            self.da_bao_sai_luot_nay = false;
        }

        // 1. Lưu phím vừa bấm vào danh sách đang giữ
        if !self.phim_da_doan_dung.contains(&so_phim) {
            self.phim_da_doan_dung.push(so_phim);
        }

        // 2. Nếu phím vừa bấm không nằm trong hợp âm -> Báo lỗi sai và trừ điểm
        if !muc_tieu_hop_am.contains(&so_phim) && !self.da_bao_sai_luot_nay {
            self.da_bao_sai_luot_nay = true;
            self.bao_sai_muc_tieu_hien_tai();
        }

        // 3. KIỂM TRA ĐIỀU KIỆN THẮNG:
        // - Số lượng phím đang giữ BẰNG số lượng phím mục tiêu (không bị bấm thừa)
        // - VÀ tất cả các phím mục tiêu đều nằm trong danh sách đang giữ
        let hoan_thanh = self.phim_da_doan_dung.len() == muc_tieu_hop_am.len()
            && muc_tieu_hop_am.iter().all(|phim| self.phim_da_doan_dung.contains(phim));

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
                if let Some(mut timer) = tree.create_timer(CUA_SO_HOP_AM_NGHE_GIAY) {
                    timer.connect("timeout", &callable);
                }
            }
        }
    }

    #[func]
    pub fn xu_ly_phim_nha(&mut self, so_phim: i32) {
        if self.vi_tri_dang_danh >= self.muc_tieu_hien_tai.len() { return; }

        let dang_giu_phim_nay = self.phim_da_doan_dung.contains(&so_phim);
        if !dang_giu_phim_nay {
            return;
        }

        // Khi nhả phím ra, lập tức xóa nó khỏi danh sách đang giữ
        self.phim_da_doan_dung.retain(|&x| x != so_phim);

        let muc_tieu_hop_am = self.muc_tieu_hien_tai[self.vi_tri_dang_danh].clone();

        // Nếu người chơi đang giữ nốt (Đúng + Sai), việc nhả nốt Sai ra có thể làm hợp âm trở thành ĐÚNG toàn bộ
        let hoan_thanh = self.phim_da_doan_dung.len() == muc_tieu_hop_am.len()
            && muc_tieu_hop_am.iter().all(|phim| self.phim_da_doan_dung.contains(phim));

        if hoan_thanh {
            self.hoan_thanh_muc_tieu();
            return;
        }

        // Nếu mục tiêu là hợp âm (>= 2 nốt) mà bấm riêng lẻ rồi nhả ra khi chưa đủ hợp âm -> Báo SAI ngay
        if muc_tieu_hop_am.len() > 1 && muc_tieu_hop_am.contains(&so_phim) && !self.da_bao_sai_luot_nay {
            self.da_bao_sai_luot_nay = true;
            self.bao_sai_muc_tieu_hien_tai();
        }

        if self.phim_da_doan_dung.is_empty() {
            self.luot_hop_am = self.luot_hop_am.wrapping_add(1);
            self.da_bao_sai_luot_nay = false;
        }
    }

    fn hoan_thanh_muc_tieu(&mut self) {
        let muc_tieu_hop_am = self.muc_tieu_hien_tai[self.vi_tri_dang_danh].clone();

        self.so_lan_dung += 1;
        self.so_lan_doan += 1;
        self.diem += 100 * muc_tieu_hop_am.len() as i32; // Cộng điểm dựa trên số lượng nốt

        let vi_tri_dang_danh = self.vi_tri_dang_danh as i32;
        self.base_mut().call("hien_thi_not_doan_dung", &[vi_tri_dang_danh.to_variant()]);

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
        }
        self.cap_nhat_diem();
    }

    #[func]
    pub fn chuyen_doi_id_thanh_ten(&self, chuoi_id: GString) -> GString {
        let chuoi_rust = chuoi_id.to_string();

        let mut tap_hop_phim = HashSet::new();
        let mut danh_sach_id = Vec::new();

        for id_str in chuoi_rust.split('_') {
            if let Ok(id) = id_str.parse::<i32>() {
                tap_hop_phim.insert(id);
                danh_sach_id.push(id);
            }
        }

        // ƯU TIÊN 1: Nếu từ 2 phím trở lên, thử dịch thành Hợp âm
        if tap_hop_phim.len() >= 2 {
            let ten_hop_am: String = HopAm::kiem_tra(&tap_hop_phim);
            if !ten_hop_am.is_empty() {
                // Trả về Hợp âm nguyên bản, không làm nhỏ số
                let chuoi_bbcode = format!("[center]{}[/center]", ten_hop_am);
                return GString::from(chuoi_bbcode);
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

        let chuoi_bbcode: String = format!("[center]{}[/center]", ket_qua.join(" "));
        GString::from(chuoi_bbcode)
    }

    #[func]
    pub fn lay_thong_tin_bai_nghe(&mut self, duong_dan: GString) {
        let json_string = FileAccess::get_file_as_string(&duong_dan);
        if let Ok(du_lieu) = serde_json::from_str::<BaiNgheJson>(&json_string.to_string()) {
            self.ten_bai_hoc = GString::from(du_lieu.ten_bai_hoc);
            self.nguoi_tao = GString::from(du_lieu.nguoi_tao);
            self.cac_bai_nghe = du_lieu.danh_sach_bai;
            self.cac_ghi_chu = du_lieu.cac_ghi_chu.unwrap_or_default();
        } else {
            godot_print!("Lỗi JSON bài nghe: {}", duong_dan);
        }
    }
    // fn sua_ghi_chu(&mut self, cac_ghi_chu: Vec<String>) {
    //     let mut noi_dung_ghi_chu = String::new();
    //     if self.dang_o_bai_so < cac_ghi_chu.len() {
    //         noi_dung_ghi_chu = cac_ghi_chu[self.dang_o_bai_so].clone();
    //     }
    //     if let Some(mut label) = self.base().try_get_node_as::<Label>("ghi_chu") {
    //         label.set_text(&noi_dung_ghi_chu);
    //     }
    // } 
    #[func]
    pub fn khoi_dong_bai_hoc(&mut self) {
        self.huy_phat_am_thanh();
        self.phien_bai = self.phien_bai.wrapping_add(1);
        self.dang_o_bai_so = 0;
        self.diem = 0;
        self.so_lan_doan = 0;
        self.so_lan_dung = 0;
        self.so_lan_sai = 0;
        self.so_lan_nghe = 0;
        self.ban_phim_midi = self.base().try_get_node_as::<BanPhimMidi>("MIDI/BanPhimPiano");
        self.nghe_lai_button = self.base().try_get_node_as::<Button>("nghe_lai");
        self.diem_label = self.base().try_get_node_as::<Label>("diem");
        self.ghi_chu_label = self.base().try_get_node_as::<Label>("ghi_chu");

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

        let path = self.duong_dan_bai_hoc.clone();
        if !path.is_empty() {
            if !self.che_do_choi_thu {
                let ls: DuLieuLichSu = DuLieuLichSu::doc_lich_su();
                if let Some(kq) = ls.lay_ket_qua("nghe_va_doan_not", &path.to_string()) {
                    self.diem_ky_luc = kq.diem_cao_nhat;
                } else {
                    self.diem_ky_luc = 0;
                }
            } else {
                self.diem_ky_luc = 0;
            }

            self.lay_thong_tin_bai_nghe(path);
            if let Some(mut label) = self.base().try_get_node_as::<Label>("ten_bai_hoc") {
                label.set_text(&format!("{}", self.ten_bai_hoc));
            }
            self.chay_bai_nghe();
        } else {
            godot_print!("Cảnh báo: Đường dẫn bài học đang trống!");
        }
    }
    #[func]
    pub fn lay_ti_le_hoan_thanh(&self) -> f32 {
        let tong = self.so_lan_dung + self.so_lan_sai;
        if tong <= 0 {
            return 0.0;
        }
        ((self.so_lan_dung as f32 / tong as f32) * 100.0).clamp(0.0, 100.0)
    }

    pub fn luu_ket_qua_nghe_not(&self) {
        if self.duong_dan_bai_hoc.is_empty() || self.che_do_choi_thu {
            return;
        }
        let ti_le: f32 = self.lay_ti_le_hoan_thanh();
        let hang: &str = DuLieuLichSu::tinh_hang(ti_le);
        let mut ls: DuLieuLichSu = DuLieuLichSu::doc_lich_su();
        ls.cap_nhat_ket_qua(
            "nghe_va_doan_not",
            &self.duong_dan_bai_hoc.to_string(),
            self.diem,
            ti_le,
            hang,
        );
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
        self.huy_phat_am_thanh();
        self.dang_o_bai_so += 1;

        if self.dang_o_bai_so >= self.cac_bai_nghe.len() {
            self.luu_ket_qua_nghe_not();
            self.base_mut().emit_signal("xong_het_bai", &[]);
            return;
        }
        self.chay_bai_nghe();
    }

    #[func]
    pub fn thoat_choi_thu(&mut self) {
        self.huy_phat_am_thanh();
        self.base_mut().queue_free();
    }
}

#[godot_api]
impl IControl for HocNgheNot {
    fn exit_tree(&mut self) {
        self.huy_phat_am_thanh();
    }
}

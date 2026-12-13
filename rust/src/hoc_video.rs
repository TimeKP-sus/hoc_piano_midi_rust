use godot::builtin::{Array, Dictionary, GString};
use godot::classes::{Control, FileAccess, IControl, file_access::ModeFlags};
use godot::global::godot_print;
use godot::obj::Gd;
use godot::{
    obj::Base, prelude::{GodotClass, godot_api}
};
use serde::Deserialize;

use crate::du_lieu_lich_su::DuLieuLichSu;

#[derive(Deserialize, Debug)]
pub struct MocThoiGian {
    pub thoi_gian: f32,
    pub tieu_de: String,
}

#[derive(Deserialize, Debug)]
pub struct VideoJson {
    pub ten_bai_hoc: String,
    pub nguoi_tao: String,
    pub duong_dan_video: String,
    pub cac_moc_thoi_gian: Option<Vec<MocThoiGian>>
}

#[derive(GodotClass)]
#[class(init, base=Control)] 
pub struct HocVideo {
    #[base]
    base: Base<Control>,
    #[export]
    duong_dan_bai_hoc: GString,
    #[export]
    duong_dan_video: GString,
    ten_bai_hoc: GString,
    nguoi_tao: GString,
    cac_moc_thoi_gian: Option<Vec<MocThoiGian>>,
    da_ghi_luot_choi_phien_nay: bool,
}

#[godot_api]
impl HocVideo {
    /// Hàm này được GDScript gọi để truyền đường dẫn file JSON vào
    #[func]
    pub fn doc_file_json(&mut self, duong_dan_file: GString) -> bool {
        self.da_ghi_luot_choi_phien_nay = false;
        let file_access: Option<Gd<FileAccess>> = FileAccess::open(&duong_dan_file, ModeFlags::READ);
        
        if let Some(file) = file_access {
            let noi_dung: String = file.get_as_text().to_string();
            
            match serde_json::from_str::<VideoJson>(&noi_dung) {
                Ok(mut data) => {
                    if let Some(ref mut mocs) = data.cac_moc_thoi_gian {
                        mocs.sort_by(|a, b| {
                            a.thoi_gian
                                .partial_cmp(&b.thoi_gian)
                                .unwrap_or(std::cmp::Ordering::Equal)
                        });
                    }
                    self.duong_dan_bai_hoc = duong_dan_file;
                    self.ten_bai_hoc = GString::from(data.ten_bai_hoc);
                    self.nguoi_tao = GString::from(data.nguoi_tao);
                    self.duong_dan_video = GString::from(data.duong_dan_video);
                    self.cac_moc_thoi_gian = data.cac_moc_thoi_gian;
                    return true;
                }
                Err(e) => {
                    godot_print!("Lỗi parse JSON: {}", e);
                }
            }
        } else {
            godot_print!("Không thể mở file: {}", duong_dan_file);
        }

        // Đặt lại trạng thái cũ nếu đọc thất bại
        self.ten_bai_hoc = GString::new();
        self.nguoi_tao = GString::new();
        self.duong_dan_video = GString::new();
        self.cac_moc_thoi_gian = None;
        false
    }

    #[func]
    pub fn get_ten_bai_hoc(&self) -> GString {
        self.ten_bai_hoc.clone()
    }

    #[func]
    pub fn get_nguoi_tao(&self) -> GString {
        self.nguoi_tao.clone()
    }

    /// Trả về Array chứa Dictionary để GDScript có thể loop và lấy data
    #[func]
    pub fn get_cac_moc_thoi_gian(&self) -> Array<Dictionary> {
        let mut array: Array<Dictionary> = Array::new();
        if let Some(ref mocs) = self.cac_moc_thoi_gian {
            for moc in mocs {
                let mut dict: Dictionary = Dictionary::new();
                let _ = dict.insert("thoi_gian", moc.thoi_gian as f64);
                let _ = dict.insert("tieu_de", GString::from(&moc.tieu_de));
                array.push(&dict);
            }
        }
        
        array
    }
    #[func]
    pub fn cap_nhat_tien_do_video(&mut self, thoi_gian_hien_tai: f32, tong_thoi_gian: f32) {
        if self.duong_dan_bai_hoc.is_empty()
            || !thoi_gian_hien_tai.is_finite()
            || !tong_thoi_gian.is_finite()
            || tong_thoi_gian <= 0.0
        {
            return;
        }
        let ti_le: f32 = ((thoi_gian_hien_tai / tong_thoi_gian) * 100.0).clamp(0.0, 100.0);
        let diem: i32 = ti_le.round() as i32;
        let hang: &str = DuLieuLichSu::tinh_hang(ti_le);
        let path_str = self.duong_dan_bai_hoc.to_string();

        let mut ls: DuLieuLichSu = DuLieuLichSu::doc_lich_su();
        if self.da_ghi_luot_choi_phien_nay {
            // Không cộng thêm `so_lan_choi` trong cùng một phiên xem
            let khoa = DuLieuLichSu::tao_khoa("xem_video", &path_str);
            if let Some(muc) = ls.danh_sach_ket_qua.get_mut(&khoa) {
                let mut co_doi = false;
                if diem > muc.diem_cao_nhat {
                    muc.diem_cao_nhat = diem;
                    co_doi = true;
                }
                if ti_le > muc.ti_le_hoan_thanh {
                    muc.ti_le_hoan_thanh = ti_le;
                    muc.hang_tot_nhat = hang.to_string();
                    co_doi = true;
                }
                if ti_le >= 50.0 && !muc.da_hoan_thanh {
                    muc.da_hoan_thanh = true;
                    co_doi = true;
                }
                if co_doi {
                    ls.luu_lich_su();
                }
            }
            return;
        }

        self.da_ghi_luot_choi_phien_nay = true;
        ls.cap_nhat_ket_qua("xem_video", &path_str, diem, ti_le, hang);
    }

    #[func]
    pub fn khoi_dong_bai_hoc(&mut self) {
        let path: GString = self.duong_dan_bai_hoc.clone();
        if !path.is_empty() {
            self.doc_file_json(path);
        }
    }
}

#[godot_api]
impl IControl for HocVideo {
    fn ready(&mut self) {
        godot_print!("Ready HocVideo (Rust)");
    }
}
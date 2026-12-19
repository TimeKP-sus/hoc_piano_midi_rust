use godot::builtin::{Array, Dictionary, GString};
use godot::classes::{Control, DirAccess, FileAccess, IControl};
use godot::global::godot_print;
use godot::{
    obj::Base,
    prelude::{GodotClass, godot_api},
};
use serde::Deserialize;

use crate::du_lieu_lich_su::DuLieuLichSu;
use crate::ham_phu::lay_duong_dan_goc;

#[derive(Deserialize, Debug)]
pub struct ChuongJson {
    pub ten_chuong: String,
    pub bai_hoc: Vec<BaiHocJson>,
}

#[derive(Deserialize, Debug)]
pub struct BaiHocJson {
    pub ten_bai_hoc: String,
    pub loai_bai_hoc: String,
    pub duong_dan: String,
    #[serde(default)]
    pub nguoi_tao: String,
}

#[derive(Clone, Debug)]
struct ThongTinChuong {
    ten_file: String,
    ten_chuong: String,
    tong_bai: i32,
    so_bai_hoan_thanh: i32,
    ti_le_hoan_thanh: f32,
    so_choi_sheet: i32,
    so_luyen_tap: i32,
    so_nghe_not: i32,
    so_tim_not: i32,
    so_video: i32,
    chuoi_tim_kiem: String,
    chuoi_tim_kiem_khong_dau: String,
}

fn bo_dau_tieng_viet(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| match c {
            'à' | 'á' | 'ạ' | 'ả' | 'ã' | 'â' | 'ầ' | 'ấ' | 'ậ' | 'ẩ' | 'ẫ' | 'ă' | 'ằ'
            | 'ắ' | 'ặ' | 'ẳ' | 'ẵ' => 'a',
            'è' | 'é' | 'ẹ' | 'ẻ' | 'ẽ' | 'ê' | 'ề' | 'ế' | 'ệ' | 'ể' | 'ễ' => 'e',
            'ì' | 'í' | 'ị' | 'ỉ' | 'ĩ' => 'i',
            'ò' | 'ó' | 'ọ' | 'ỏ' | 'õ' | 'ô' | 'ồ' | 'ố' | 'ộ' | 'ổ' | 'ỗ' | 'ơ' | 'ờ'
            | 'ớ' | 'ợ' | 'ở' | 'ỡ' => 'o',
            'ù' | 'ú' | 'ụ' | 'ủ' | 'ũ' | 'ư' | 'ừ' | 'ứ' | 'ự' | 'ử' | 'ữ' => 'u',
            'ỳ' | 'ý' | 'ỵ' | 'ỷ' | 'ỹ' => 'y',
            'đ' => 'd',
            _ => c,
        })
        .collect()
}

/// Đọc và sắp xếp theo tên file toàn bộ tệp JSON chương trong bai_hoc/danh_sach
fn doc_tat_ca_chuong_json() -> Vec<(String, ChuongJson)> {
    let mut ds_ten_file: Vec<String> = Vec::new();
    let thu_muc = format!("{}bai_hoc/danh_sach", lay_duong_dan_goc());
    if let Some(mut dir) = DirAccess::open(&thu_muc) {
        dir.list_dir_begin();
        let mut ten_file: GString = dir.get_next();

        while !ten_file.to_string().is_empty() {
            let ten_str: String = ten_file.to_string();
            if !dir.current_is_dir() && ten_str.ends_with(".json") {
                ds_ten_file.push(ten_str);
            }
            ten_file = dir.get_next();
        }
    }

    // Sắp xếp tên file tăng dần để các chương luôn hiển thị đúng thứ tự
    ds_ten_file.sort();

    let mut ket_qua = Vec::new();
    for ten_file in ds_ten_file {
        let duong_dan: String = format!("{}bai_hoc/danh_sach/{}", lay_duong_dan_goc(), ten_file);
        let file_text: GString = FileAccess::get_file_as_string(&duong_dan);
        if let Ok(data) = serde_json::from_str::<ChuongJson>(&file_text.to_string()) {
            ket_qua.push((ten_file, data));
        }
    }
    ket_qua
}

fn thu_thap_thong_tin_cac_chuong() -> Vec<ThongTinChuong> {
    let lich_su = DuLieuLichSu::doc_lich_su();
    let cac_chuong = doc_tat_ca_chuong_json();
    let mut ket_qua = Vec::with_capacity(cac_chuong.len());

    for (ten_file, chuong) in cac_chuong {
        let tong_bai: i32 = chuong.bai_hoc.len() as i32;
        let mut so_bai_hoan_thanh: i32 = 0;
        let mut so_choi_sheet: i32 = 0;
        let mut so_luyen_tap: i32 = 0;
        let mut so_nghe_not: i32 = 0;
        let mut so_tim_not: i32 = 0;
        let mut so_video: i32 = 0;
        let mut gop_tim_kiem = format!("{} {}", chuong.ten_chuong, ten_file);

        for bai in &chuong.bai_hoc {
            gop_tim_kiem.push(' ');
            gop_tim_kiem.push_str(&bai.ten_bai_hoc);

            match bai.loai_bai_hoc.as_str() {
                "choi_sheet" => so_choi_sheet += 1,
                "tap_luyen_sheet" | "luyen_tap_sheet" => so_luyen_tap += 1,
                "nghe_va_doan_not" => so_nghe_not += 1,
                "tim_not" => so_tim_not += 1,
                "xem_video" => so_video += 1,
                _ => {}
            }

            if let Some(kq) = lich_su.lay_ket_qua(&bai.loai_bai_hoc, &bai.duong_dan) {
                if kq.da_hoan_thanh {
                    so_bai_hoan_thanh += 1;
                }
            }
        }

        let ti_le_hoan_thanh = if tong_bai > 0 {
            (so_bai_hoan_thanh as f32) * 100.0 / (tong_bai as f32)
        } else {
            0.0
        };

        let chuoi_thuong = gop_tim_kiem.to_lowercase();
        let chuoi_khong_dau = bo_dau_tieng_viet(&gop_tim_kiem);

        ket_qua.push(ThongTinChuong {
            ten_file,
            ten_chuong: chuong.ten_chuong,
            tong_bai,
            so_bai_hoan_thanh,
            ti_le_hoan_thanh,
            so_choi_sheet,
            so_luyen_tap,
            so_nghe_not,
            so_tim_not,
            so_video,
            chuoi_tim_kiem: chuoi_thuong,
            chuoi_tim_kiem_khong_dau: chuoi_khong_dau,
        });
    }

    ket_qua
}

#[derive(GodotClass)]
#[class(init, base = Control)]
pub struct DanhSachBaiHoc {
    #[base]
    base: Base<Control>,
}

#[godot_api]
impl DanhSachBaiHoc {
    #[func]
    /// ten_chuong, ten_file
    pub fn lay_danh_sach_chuong(&self) -> Array<Dictionary> {
        let mut danh_sach = Array::<Dictionary>::new();
        for (ten_file, data) in doc_tat_ca_chuong_json() {
            let mut dict = Dictionary::new();
            dict.set("ten_file", GString::from(&ten_file));
            dict.set("ten_chuong", data.ten_chuong);
            danh_sach.push(&dict);
        }
        danh_sach
    }

    /// Lọc & sắp xếp tổng quan tất cả các chương cho Panel Tổng Chương
    /// che_do_loc: 0=Tất cả, 1=Chưa học, 2=Chưa hoàn thành, 3=Đã hoàn thành,
    /// 4=Có Chơi Sheet, 5=Có Luyện tập, 6=Có Nghe nốt, 7=Có Tìm nốt, 8=Có Video
    /// kieu_sap_xep: 0=Mặc định, 1=Tên A->Z, 2=Tên Z->A, 3=Nhiều bài nhất, 4=Tiến độ cao nhất
    #[func]
    pub fn loc_danh_sach_chuong(
        &self,
        tu_khoa: GString,
        che_do_loc: i32,
        kieu_sap_xep: i32,
    ) -> Array<Dictionary> {
        let tk_raw = tu_khoa.to_string().trim().to_string();
        let tk_thuong = tk_raw.to_lowercase();
        let tk_khong_dau = bo_dau_tieng_viet(&tk_raw);

        let mut ds: Vec<ThongTinChuong> = thu_thap_thong_tin_cac_chuong()
            .into_iter()
            .filter(|c| {
                let khop_tu_khoa = tk_thuong.is_empty()
                    || c.chuoi_tim_kiem.contains(&tk_thuong)
                    || c.chuoi_tim_kiem_khong_dau.contains(&tk_khong_dau);
                if !khop_tu_khoa {
                    return false;
                }

                match che_do_loc {
                    1 => c.so_bai_hoan_thanh == 0,
                    2 => c.tong_bai > 0 && c.so_bai_hoan_thanh < c.tong_bai,
                    3 => c.tong_bai > 0 && c.so_bai_hoan_thanh >= c.tong_bai,
                    4 => c.so_choi_sheet > 0,
                    5 => c.so_luyen_tap > 0,
                    6 => c.so_nghe_not > 0,
                    7 => c.so_tim_not > 0,
                    8 => c.so_video > 0,
                    _ => true,
                }
            })
            .collect();

        match kieu_sap_xep {
            1 => ds.sort_by(|a, b| a.ten_chuong.to_lowercase().cmp(&b.ten_chuong.to_lowercase())),
            2 => ds.sort_by(|a, b| b.ten_chuong.to_lowercase().cmp(&a.ten_chuong.to_lowercase())),
            3 => ds.sort_by(|a, b| {
                b.tong_bai
                    .cmp(&a.tong_bai)
                    .then_with(|| a.ten_chuong.to_lowercase().cmp(&b.ten_chuong.to_lowercase()))
            }),
            4 => ds.sort_by(|a, b| {
                b.ti_le_hoan_thanh
                    .total_cmp(&a.ti_le_hoan_thanh)
                    .then_with(|| b.tong_bai.cmp(&a.tong_bai))
            }),
            _ => {}
        }

        let mut out = Array::<Dictionary>::new();
        for c in ds {
            let mut d = Dictionary::new();
            d.set("ten_file", GString::from(&c.ten_file));
            d.set("ten_chuong", GString::from(&c.ten_chuong));
            d.set("tong_bai", c.tong_bai);
            d.set("so_bai_hoan_thanh", c.so_bai_hoan_thanh);
            d.set("ti_le_hoan_thanh", c.ti_le_hoan_thanh);
            d.set("so_choi_sheet", c.so_choi_sheet);
            d.set("so_luyen_tap", c.so_luyen_tap);
            d.set("so_nghe_not", c.so_nghe_not);
            d.set("so_tim_not", c.so_tim_not);
            d.set("so_video", c.so_video);
            out.push(&d);
        }
        out
    }
    #[func]
    /// ten_bai_hoc, loai_bai_hoc, duong_dan, nguoi_tao, diem_cao_nhat, ti_le_hoan_thanh, so_lan_choi, hang_tot_nhat
    pub fn lay_json_bai_hoc(&self, ten_chuong: GString) -> Array<Dictionary> {
        let mut danh_sach_bai_hoc: Array<Dictionary> = Array::<Dictionary>::new();
        let duong_dan = format!("{}bai_hoc/danh_sach/{}", lay_duong_dan_goc(), ten_chuong);
        godot_print!("Đang đọc file JSON: {}", duong_dan);
        let chuong_json: GString = FileAccess::get_file_as_string(&duong_dan);
        let lich_su: DuLieuLichSu = DuLieuLichSu::doc_lich_su();

        match serde_json::from_str::<ChuongJson>(&chuong_json.to_string()) {
            Ok(du_lieu) => {
                for bai in du_lieu.bai_hoc {
                    let mut dict: Dictionary = Dictionary::new();
                    let nguoi_tao: String = if bai.nguoi_tao.is_empty() {
                        String::from("không có")
                    } else {
                        bai.nguoi_tao
                    };

                    let (diem, ti_le, so_lan, da_xong, hang) =
                        if let Some(kq) = lich_su.lay_ket_qua(&bai.loai_bai_hoc, &bai.duong_dan) {
                            (
                                kq.diem_cao_nhat,
                                kq.ti_le_hoan_thanh,
                                kq.so_lan_choi,
                                kq.da_hoan_thanh,
                                kq.hang_tot_nhat.clone(),
                            )
                        } else {
                            (0, 0.0_f32, 0, false, String::from("-"))
                        };

                    dict.set("ten_bai_hoc", bai.ten_bai_hoc);
                    dict.set("loai_bai_hoc", bai.loai_bai_hoc);
                    dict.set("duong_dan", bai.duong_dan);
                    dict.set("nguoi_tao", nguoi_tao);
                    dict.set("diem_cao_nhat", diem);
                    dict.set("ti_le_hoan_thanh", ti_le);
                    dict.set("so_lan_choi", so_lan);
                    dict.set("da_hoan_thanh", da_xong);
                    dict.set("hang_tot_nhat", GString::from(&hang));
                    danh_sach_bai_hoc.push(&dict);
                }
            }
            Err(e) => godot_print!("Lỗi json bài học: {}", e),
        }
        danh_sach_bai_hoc
    }

    #[func]
    pub fn lay_thong_tin_lich_su(
        &self,
        loai_bai_hoc: GString,
        duong_dan_bai: GString,
    ) -> Dictionary {
        let lich_su: DuLieuLichSu = DuLieuLichSu::doc_lich_su();
        let mut dict: Dictionary = Dictionary::new();
        if let Some(kq) = lich_su.lay_ket_qua(&loai_bai_hoc.to_string(), &duong_dan_bai.to_string())
        {
            dict.set("diem_cao_nhat", kq.diem_cao_nhat);
            dict.set("ti_le_hoan_thanh", kq.ti_le_hoan_thanh);
            dict.set("so_lan_choi", kq.so_lan_choi);
            dict.set("da_hoan_thanh", kq.da_hoan_thanh);
            dict.set("hang_tot_nhat", GString::from(&kq.hang_tot_nhat));
        } else {
            dict.set("diem_cao_nhat", 0);
            dict.set("ti_le_hoan_thanh", 0.0_f32);
            dict.set("so_lan_choi", 0);
            dict.set("da_hoan_thanh", false);
            dict.set("hang_tot_nhat", GString::from("-"));
        }
        dict
    }
}

#[godot_api]
impl IControl for DanhSachBaiHoc {}

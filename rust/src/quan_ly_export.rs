use godot::builtin::{Array, Dictionary, GString};
use godot::classes::RefCounted;
use godot::global::godot_print;
use godot::obj::Base;
use godot::prelude::{godot_api, GodotClass};
use serde_json::Value;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use crate::quan_ly_import::lay_path_bai_hoc_app;

const TAT_CA_THU_MUC_CON: &[&str] = &[
    "choi_sheet",
    "danh_sach",
    "loi",
    "luyen_tap_sheet",
    "nghe_va_doan_not",
    "nhac",
    "tim_not",
    "video",
    "xem_video",
];

/// Làm sạch tên thư mục gói export (bỏ ký tự cấm trên Windows)
fn lam_sach_ten_thu_muc(ten: &str) -> String {
    let sach: String = ten
        .trim()
        .chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '_',
            _ => c,
        })
        .collect();
    if sach.is_empty() {
        "bai_hoc_export".to_string()
    } else {
        sach
    }
}

/// Kiểm tra xem đích xuất có trùng hoặc nằm bên trong thư mục bai_hoc nguồn hay không
fn dich_trung_hoac_nam_trong_nguon(dst: &Path, src: &Path) -> bool {
    let Ok(src_can) = fs::canonicalize(src) else {
        return false;
    };
    if let Ok(dst_can) = fs::canonicalize(dst) {
        return dst_can == src_can || dst_can.starts_with(&src_can);
    }
    if let Some(parent) = dst.parent() {
        if let Ok(p_can) = fs::canonicalize(parent) {
            return p_can == src_can || p_can.starts_with(&src_can);
        }
    }
    false
}

/// Quy đổi đường dẫn kiểu "res://bai_hoc/choi_sheet/a.json" thành (thu_muc_con, ten_file, path_thuc)
fn tach_duong_dan_bai_hoc(
    duong_dan_raw: &str,
    thu_muc_mac_dinh: Option<&str>,
    app_bai_hoc: &Path,
) -> Option<(String, String, PathBuf)> {
    let s = duong_dan_raw.trim().replace('\\', "/");
    if s.is_empty() {
        return None;
    }

    // Trường hợp đường dẫn có chứa "bai_hoc/<sub_dir>/<file_name>"
    if let Some(pos) = s.find("bai_hoc/") {
        let phan_sau = &s[pos + "bai_hoc/".len()..];
        let parts: Vec<&str> = phan_sau.split('/').filter(|x| !x.is_empty()).collect();
        if parts.len() >= 2 {
            let sub = parts[0].to_string();
            let file_name = parts[parts.len() - 1].to_string();
            let full = app_bai_hoc.join(&sub).join(&file_name);
            return Some((sub, file_name, full));
        }
    }

    // Trường hợp đường dẫn tuyệt đối hoặc chỉ có tên file kèm thư mục mặc định
    let p = Path::new(&s);
    if let Some(fname) = p.file_name().and_then(|n| n.to_str()) {
        if let Some(sub) = thu_muc_mac_dinh {
            let full = if p.is_absolute() && p.is_file() {
                p.to_path_buf()
            } else {
                app_bai_hoc.join(sub).join(fname)
            };
            return Some((sub.to_string(), fname.to_string(), full));
        }
    }
    None
}

/// Sao chép 1 tệp sang thư mục gói đích (chống chép trùng nhờ HashSet)
fn chep_tep_neu_chua_co(
    src_file: &Path,
    dst_root: &Path,
    sub_dir: &str,
    ten_file: &str,
    da_chep: &mut HashSet<String>,
    dem_xuat: &mut i32,
    canh_bao: &mut Array<GString>,
) {
    let khoa = format!("{}/{}", sub_dir, ten_file.to_lowercase());
    if da_chep.contains(&khoa) {
        return;
    }
    if !src_file.is_file() {
        canh_bao.push(&GString::from(format!(
            "Thiếu tệp nguồn: {}/{}",
            sub_dir, ten_file
        )));
        return;
    }
    let dst_dir = dst_root.join(sub_dir);
    if let Err(e) = fs::create_dir_all(&dst_dir) {
        canh_bao.push(&GString::from(format!("Lỗi tạo thư mục {}: {}", sub_dir, e)));
        return;
    }
    match fs::copy(src_file, dst_dir.join(ten_file)) {
        Ok(_) => {
            da_chep.insert(khoa);
            *dem_xuat += 1;
        }
        Err(e) => {
            canh_bao.push(&GString::from(format!(
                "Lỗi chép {}/{}: {}",
                sub_dir, ten_file, e
            )));
        }
    }
}

/// Đọc thêm tài nguyên phụ (nhạc nền, lời hát) mà một tệp choi_sheet tham chiếu tới
fn export_tai_nguyen_cua_sheet(
    sheet_path: &Path,
    app_bai_hoc: &Path,
    dst_root: &Path,
    da_chep: &mut HashSet<String>,
    dem_xuat: &mut i32,
    canh_bao: &mut Array<GString>,
) {
    let Ok(txt) = fs::read_to_string(sheet_path) else {
        return;
    };
    let Ok(val) = serde_json::from_str::<Value>(&txt) else {
        return;
    };

    for (truong, tm_mac_dinh) in [("duong_dan_nhac", "nhac"), ("duong_dan_loi", "loi")] {
        if let Some(p_str) = val.get(truong).and_then(|v| v.as_str()) {
            if let Some((sub, fname, full)) =
                tach_duong_dan_bai_hoc(p_str, Some(tm_mac_dinh), app_bai_hoc)
            {
                chep_tep_neu_chua_co(&full, dst_root, &sub, &fname, da_chep, dem_xuat, canh_bao);
            }
        }
    }
}

#[derive(GodotClass)]
#[class(init, base = RefCounted)]
pub struct QuanLyExport {
    #[base]
    base: Base<RefCounted>,
}

#[godot_api]
impl QuanLyExport {
    /// Lấy danh sách các chương hiện có trong bai_hoc/danh_sach để hiển thị lên OptionButton
    #[func]
    pub fn lay_danh_sach_chuong(&self) -> Array<Dictionary> {
        let mut arr: Array<Dictionary> = Array::new();
        let ds_dir = lay_path_bai_hoc_app().join("danh_sach");
        let Ok(entries) = fs::read_dir(&ds_dir) else {
            return arr;
        };

        let mut tam: Vec<(String, String)> = Vec::new();
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let ten_file = entry.file_name().to_string_lossy().to_string();
            if !ten_file.to_lowercase().ends_with(".json") {
                continue;
            }
            let ten_chuong = fs::read_to_string(&path)
                .ok()
                .and_then(|s| serde_json::from_str::<Value>(&s).ok())
                .and_then(|v| v.get("ten_chuong").and_then(|x| x.as_str()).map(|x| x.to_string()))
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| ten_file.clone());
            tam.push((ten_file, ten_chuong));
        }

        tam.sort_by(|a, b| a.1.to_lowercase().cmp(&b.1.to_lowercase()));
        for (ten_file, ten_chuong) in tam {
            let mut d = Dictionary::new();
            let _ = d.insert("ten_file", GString::from(&ten_file));
            let _ = d.insert("ten_chuong", GString::from(&ten_chuong));
            arr.push(&d);
        }
        arr
    }

    /// 1. Export TOÀN BỘ 9 thư mục con trong bai_hoc sang một thư mục gói mới
    #[func]
    pub fn export_toan_bo(&self, thu_muc_dich: GString, ten_goi: GString) -> Dictionary {
        let mut kq = Dictionary::new();
        let app_bai_hoc = lay_path_bai_hoc_app();
        let dich_cha = PathBuf::from(thu_muc_dich.to_string().trim());

        if !dich_cha.is_dir() {
            let _ = kq.insert("thanh_cong", false);
            let _ = kq.insert("thong_bao", GString::from("Thư mục đích không tồn tại!"));
            return kq;
        }

        let ten_goi_sach = lam_sach_ten_thu_muc(&ten_goi.to_string());
        let dst_root = dich_cha.join(&ten_goi_sach);

        if dich_trung_hoac_nam_trong_nguon(&dst_root, &app_bai_hoc) {
            let _ = kq.insert("thanh_cong", false);
            let _ = kq.insert(
                "thong_bao",
                GString::from("Không thể xuất gói đè vào bên trong thư mục bai_hoc của ứng dụng!"),
            );
            return kq;
        }

        let mut da_chep = HashSet::new();
        let mut dem_xuat: i32 = 0;
        let mut canh_bao: Array<GString> = Array::new();

        for &sub in TAT_CA_THU_MUC_CON {
            let src_dir = app_bai_hoc.join(sub);
            if !src_dir.is_dir() {
                continue;
            }
            if let Ok(entries) = fs::read_dir(&src_dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if !path.is_file() {
                        continue;
                    }
                    let ten_file = entry.file_name().to_string_lossy().to_string();
                    // Bỏ qua tệp .import của Godot nếu xuất từ chế độ Editor
                    if ten_file.to_lowercase().ends_with(".import") {
                        continue;
                    }
                    chep_tep_neu_chua_co(
                        &path,
                        &dst_root,
                        sub,
                        &ten_file,
                        &mut da_chep,
                        &mut dem_xuat,
                        &mut canh_bao,
                    );
                }
            }
        }

        godot_print!(
            "[QuanLyExport] Export toàn bộ -> {} ({} tệp)",
            dst_root.display(),
            dem_xuat
        );

        let _ = kq.insert("thanh_cong", dem_xuat > 0);
        let _ = kq.insert("so_tep_da_xuat", dem_xuat);
        let _ = kq.insert("duong_dan_goi", GString::from(dst_root.to_string_lossy().as_ref()));
        let _ = kq.insert("canh_bao", canh_bao);
        let _ = kq.insert(
            "thong_bao",
            GString::from(format!(
                "Đã xuất toàn bộ {} tệp ra thư mục: {}",
                dem_xuat,
                dst_root.display()
            )),
        );
        kq
    }

    /// 2. Export thông minh THEO 1 CHƯƠNG: tự động gom đủ file bài học, sheet gốc, nhạc, lời & video đi kèm
    #[func]
    pub fn export_theo_chuong(
        &self,
        ten_file_chuong: GString,
        thu_muc_dich: GString,
        ten_goi: GString,
    ) -> Dictionary {
        let mut kq: Dictionary = Dictionary::new();
        let app_bai_hoc: PathBuf = lay_path_bai_hoc_app();
        let dich_cha: PathBuf = PathBuf::from(thu_muc_dich.to_string().trim());
        let file_chuong: String = ten_file_chuong.to_string().trim().to_string();

        if !dich_cha.is_dir() {
            let _ = kq.insert("thanh_cong", false);
            let _ = kq.insert("thong_bao", GString::from("Thư mục đích không tồn tại!"));
            return kq;
        }

        let src_chuong = app_bai_hoc.join("danh_sach").join(&file_chuong);
        let Ok(noi_dung) = fs::read_to_string(&src_chuong) else {
            let _ = kq.insert("thanh_cong", false);
            let _ = kq.insert("thong_bao", GString::from("Không đọc được tệp chương đã chọn!"));
            return kq;
        };
        let Ok(chuong_val) = serde_json::from_str::<Value>(&noi_dung) else {
            let _ = kq.insert("thanh_cong", false);
            let _ = kq.insert("thong_bao", GString::from("Tệp chương JSON bị lỗi cú pháp!"));
            return kq;
        };

        let ten_goi_sach = lam_sach_ten_thu_muc(&ten_goi.to_string());
        let dst_root = dich_cha.join(&ten_goi_sach);

        if dich_trung_hoac_nam_trong_nguon(&dst_root, &app_bai_hoc) {
            let _ = kq.insert("thanh_cong", false);
            let _ = kq.insert(
                "thong_bao",
                GString::from("Không thể xuất gói đè vào bên trong thư mục bai_hoc của ứng dụng!"),
            );
            return kq;
        }

        let mut da_chep = HashSet::new();
        let mut dem_xuat: i32 = 0;
        let mut canh_bao: Array<GString> = Array::new();

        // Chép tệp chương chính vào danh_sach/
        chep_tep_neu_chua_co(
            &src_chuong,
            &dst_root,
            "danh_sach",
            &file_chuong,
            &mut da_chep,
            &mut dem_xuat,
            &mut canh_bao,
        );

        // Duyệt từng bài học trong chương để gom đủ tệp JSON + tài nguyên phụ thuộc
        if let Some(ds_bai) = chuong_val.get("bai_hoc").and_then(|v| v.as_array()) {
            for bai in ds_bai {
                let loai = bai.get("loai_bai_hoc").and_then(|v| v.as_str()).unwrap_or("");
                let duong_dan = bai.get("duong_dan").and_then(|v| v.as_str()).unwrap_or("");

                let tm_mac_dinh = match loai {
                    "choi_sheet" => "choi_sheet",
                    "tap_luyen_sheet" | "luyen_tap_sheet" => "luyen_tap_sheet",
                    "tim_not" => "tim_not",
                    "nghe_va_doan_not" => "nghe_va_doan_not",
                    "xem_video" => "xem_video",
                    _ => continue,
                };

                let Some((sub, fname, bai_path)) =
                    tach_duong_dan_bai_hoc(duong_dan, Some(tm_mac_dinh), &app_bai_hoc)
                else {
                    continue;
                };

                chep_tep_neu_chua_co(
                    &bai_path,
                    &dst_root,
                    &sub,
                    &fname,
                    &mut da_chep,
                    &mut dem_xuat,
                    &mut canh_bao,
                );

                // Gom tài nguyên phụ thuộc theo loại bài
                match tm_mac_dinh {
                    "choi_sheet" => {
                        export_tai_nguyen_cua_sheet(
                            &bai_path,
                            &app_bai_hoc,
                            &dst_root,
                            &mut da_chep,
                            &mut dem_xuat,
                            &mut canh_bao,
                        );
                    }
                    "luyen_tap_sheet" => {
                        if let Ok(txt) = fs::read_to_string(&bai_path) {
                            if let Ok(v) = serde_json::from_str::<Value>(&txt) {
                                if let Some(s_path) =
                                    v.get("duong_dan_sheet").and_then(|x| x.as_str())
                                {
                                    if let Some((s_sub, s_name, s_full)) = tach_duong_dan_bai_hoc(
                                        s_path,
                                        Some("choi_sheet"),
                                        &app_bai_hoc,
                                    ) {
                                        chep_tep_neu_chua_co(
                                            &s_full,
                                            &dst_root,
                                            &s_sub,
                                            &s_name,
                                            &mut da_chep,
                                            &mut dem_xuat,
                                            &mut canh_bao,
                                        );
                                        export_tai_nguyen_cua_sheet(
                                            &s_full,
                                            &app_bai_hoc,
                                            &dst_root,
                                            &mut da_chep,
                                            &mut dem_xuat,
                                            &mut canh_bao,
                                        );
                                    }
                                }
                            }
                        }
                    }
                    "xem_video" => {
                        if let Ok(txt) = fs::read_to_string(&bai_path) {
                            if let Ok(v) = serde_json::from_str::<Value>(&txt) {
                                if let Some(v_path) =
                                    v.get("duong_dan_video").and_then(|x| x.as_str())
                                {
                                    if let Some((v_sub, v_name, v_full)) =
                                        tach_duong_dan_bai_hoc(v_path, Some("video"), &app_bai_hoc)
                                    {
                                        chep_tep_neu_chua_co(
                                            &v_full,
                                            &dst_root,
                                            &v_sub,
                                            &v_name,
                                            &mut da_chep,
                                            &mut dem_xuat,
                                            &mut canh_bao,
                                        );
                                    }
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }
        }

        godot_print!(
            "[QuanLyExport] Export chương '{}' -> {} ({} tệp)",
            file_chuong,
            dst_root.display(),
            dem_xuat
        );

        let _ = kq.insert("thanh_cong", dem_xuat > 0);
        let _ = kq.insert("so_tep_da_xuat", dem_xuat);
        let _ = kq.insert("duong_dan_goi", GString::from(dst_root.to_string_lossy().as_ref()));
        let _ = kq.insert("canh_bao", canh_bao);
        let _ = kq.insert(
            "thong_bao",
            GString::from(format!(
                "Đã đóng gói chương ({} tệp kèm tài nguyên) tại: {}",
                dem_xuat,
                dst_root.display()
            )),
        );
        kq
    }
}

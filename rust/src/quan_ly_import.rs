use godot::builtin::{Array, Dictionary, GString};
use godot::classes::{Os, ProjectSettings, RefCounted};
use godot::global::godot_print;
use godot::obj::{Base, Gd};
use godot::prelude::{GodotClass, godot_api};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

/// 9 thư mục con chuẩn trong bai_hoc/ của ứng dụng
const THU_MUC_JSON: &[&str] = &[
    "choi_sheet",
    "danh_sach",
    "luyen_tap_sheet",
    "nghe_va_doan_not",
    "tim_not",
    "xem_video",
];

const THU_MUC_MEDIA: &[(&str, &[&str])] = &[
    ("nhac", &["mp3", "ogg", "wav", "flac"]),
    ("loi", &["mp3", "ogg", "wav", "flac"]),
    ("video", &["mp4", "ogv", "webm", "mkv"]),
];

/// Lấy đường dẫn tuyệt đối tới thư mục bai_hoc của ứng dụng (chạy đúng cả trong Editor và bản .exe)
pub fn lay_path_bai_hoc_app() -> PathBuf {
    let os: Gd<Os> = Os::singleton();
    let goc: String = if os.has_feature("editor") {
        ProjectSettings::singleton()
            .globalize_path("res://")
            .to_string()
    } else {
        PathBuf::from(os.get_executable_path().to_string())
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .to_string_lossy()
            .into_owned()
    };
    let goc_sach = goc.trim_end_matches(&['/', '\\'][..]);
    PathBuf::from(goc_sach).join("bai_hoc")
}

/// Kiểm tra xem một thư mục có chứa ít nhất 1 trong 9 thư mục con chuẩn không
fn co_chua_thu_muc_con_chuan(dir: &Path) -> bool {
    THU_MUC_JSON.iter().any(|sub| dir.join(sub).is_dir())
        || THU_MUC_MEDIA.iter().any(|(sub, _)| dir.join(sub).is_dir())
}

/// Hỗ trợ chọn thư mục mang tên bất kỳ (VD: "goi_piano_moi") HOẶC thư mục cha có chứa "bai_hoc/" bên trong
fn tim_thu_muc_goc_hop_le(duong_dan: &Path) -> Option<PathBuf> {
    if !duong_dan.is_dir() {
        return None;
    }
    if co_chua_thu_muc_con_chuan(duong_dan) {
        return Some(duong_dan.to_path_buf());
    }
    let con_bai_hoc = duong_dan.join("bai_hoc");
    if con_bai_hoc.is_dir() && co_chua_thu_muc_con_chuan(&con_bai_hoc) {
        return Some(con_bai_hoc);
    }
    None
}

/// Tránh trường hợp người dùng chọn nhầm chính thư mục bai_hoc của ứng dụng để import vào chính nó
fn la_cung_duong_dan(a: &Path, b: &Path) -> bool {
    match (fs::canonicalize(a), fs::canonicalize(b)) {
        (Ok(ca), Ok(cb)) => ca == cb,
        _ => a.to_string_lossy().to_lowercase() == b.to_string_lossy().to_lowercase(),
    }
}

/// Kiểm tra tính hợp lệ của file JSON tương ứng với từng thư mục con
fn kiem_tra_file_json(thu_muc: &str, file_path: &Path) -> Result<(), String> {
    let ext = file_path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    if ext != "json" {
        return Err("Bỏ qua (không phải tệp .json)".to_string());
    }

    let noi_dung =
        fs::read_to_string(file_path).map_err(|e| format!("Không đọc được tệp: {}", e))?;
    let val: Value = serde_json::from_str(&noi_dung).map_err(|_| "Lỗi cú pháp JSON".to_string())?;

    let Some(obj) = val.as_object() else {
        return Err("JSON không phải dạng đối tượng {}".to_string());
    };

    let hop_le = match thu_muc {
        "choi_sheet" => obj.contains_key("ten_bai_hat") || obj.contains_key("khuong_1"),
        "danh_sach" => obj.contains_key("ten_chuong") || obj.contains_key("bai_hoc"),
        "luyen_tap_sheet" => obj.contains_key("ten_bai_hoc") || obj.contains_key("duong_dan_sheet"),
        "tim_not" | "nghe_va_doan_not" => {
            obj.contains_key("ten_bai_hoc") || obj.contains_key("danh_sach_bai")
        }
        "xem_video" => obj.contains_key("ten_bai_hoc") || obj.contains_key("duong_dan_video"),
        _ => true,
    };

    if hop_le {
        Ok(())
    } else {
        Err(format!("Thiếu trường bắt buộc cho loại '{}'", thu_muc))
    }
}

/// Kiểm tra phần mở rộng của tệp media (nhạc, lời, video)
fn kiem_tra_file_media(file_path: &Path, ds_duoi: &[&str]) -> Result<(), String> {
    let ext = file_path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    if ds_duoi.contains(&ext.as_str()) {
        Ok(())
    } else {
        Err(format!(
            "Định dạng .{} không được hỗ trợ (cần: {})",
            ext,
            ds_duoi.join(", ")
        ))
    }
}

fn chep_mot_tep(
    tm: &str,
    src_file: &Path,
    ten_file: &str,
    dst_root: &Path,
    ghi_de: bool,
    da_nhap: &mut i32,
    bo_qua: &mut i32,
    so_loi: &mut i32,
    chi_tiet_loi: &mut Array<GString>,
) {
    let dst_dir = dst_root.join(tm);
    if let Err(e) = fs::create_dir_all(&dst_dir) {
        *so_loi += 1;
        chi_tiet_loi.push(&GString::from(format!("Không tạo được {}: {}", tm, e)));
        return;
    }

    let dst_file = dst_dir.join(ten_file);
    if dst_file.exists() && !ghi_de {
        *bo_qua += 1;
        return;
    }

    match fs::copy(src_file, &dst_file) {
        Ok(_) => *da_nhap += 1,
        Err(e) => {
            *so_loi += 1;
            chi_tiet_loi.push(&GString::from(format!("{}/{}: {}", tm, ten_file, e)));
        }
    }
}

#[derive(GodotClass)]
#[class(init, base = RefCounted)]
pub struct QuanLyImport {
    #[base]
    base: Base<RefCounted>,
}

#[godot_api]
impl QuanLyImport {
    /// Trả về đường dẫn thực tế thư mục bai_hoc của chương trình để hiển thị lên UI
    #[func]
    pub fn lay_thu_muc_bai_hoc_app(&self) -> GString {
        GString::from(lay_path_bai_hoc_app().to_string_lossy().as_ref())
    }

    /// Quét & kiểm tra trước thư mục người dùng chọn (chưa sao chép) để xem trước danh sách file
    #[func]
    pub fn kiem_tra_thu_muc_import(&self, duong_dan_nguon: GString) -> Dictionary {
        let mut kq = Dictionary::new();
        let nguon_raw = PathBuf::from(duong_dan_nguon.to_string().trim());
        let dst_root = lay_path_bai_hoc_app();

        let Some(src_root) = tim_thu_muc_goc_hop_le(&nguon_raw) else {
            let _ = kq.insert("hop_le", false);
            let _ = kq.insert(
                "thong_bao",
                GString::from("Thư mục không chứa các thư mục con chuẩn (choi_sheet, danh_sach, tim_not, ...)."),
            );
            return kq;
        };

        if la_cung_duong_dan(&src_root, &dst_root) {
            let _ = kq.insert("hop_le", false);
            let _ = kq.insert(
                "thong_bao",
                GString::from(
                    "Không thể chọn chính thư mục bai_hoc của ứng dụng làm nguồn import!",
                ),
            );
            return kq;
        }

        let mut chi_tiet: Array<Dictionary> = Array::new();
        let mut thong_ke_tm = Dictionary::new();
        let mut tong_hop_le: i32 = 0;
        let mut tong_loi: i32 = 0;
        let mut tong_trung: i32 = 0;

        // 1. Quét 6 thư mục JSON
        for &tm in THU_MUC_JSON {
            let src_dir = src_root.join(tm);
            if !src_dir.is_dir() {
                continue;
            }
            let mut dem_tm: i32 = 0;
            if let Ok(entries) = fs::read_dir(&src_dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if !path.is_file() {
                        continue;
                    }
                    let ten_file = entry.file_name().to_string_lossy().to_string();
                    let da_ton_tai = dst_root.join(tm).join(&ten_file).exists();

                    let mut item = Dictionary::new();
                    let _ = item.insert("thu_muc", GString::from(tm));
                    let _ = item.insert("ten_file", GString::from(&ten_file));
                    let _ = item.insert("da_ton_tai", da_ton_tai);

                    match kiem_tra_file_json(tm, &path) {
                        Ok(()) => {
                            tong_hop_le += 1;
                            dem_tm += 1;
                            if da_ton_tai {
                                tong_trung += 1;
                            }
                            let _ = item.insert("hop_le", true);
                            let _ = item.insert(
                                "ly_do",
                                GString::from(if da_ton_tai {
                                    "Trùng tên file"
                                } else {
                                    "Sẵn sàng"
                                }),
                            );
                        }
                        Err(e) => {
                            tong_loi += 1;
                            let _ = item.insert("hop_le", false);
                            let _ = item.insert("ly_do", GString::from(&e));
                        }
                    }
                    chi_tiet.push(&item);
                }
            }
            let _ = thong_ke_tm.insert(tm, dem_tm);
        }

        // 2. Quét 3 thư mục media (nhac, loi, video)
        for &(tm, ds_duoi) in THU_MUC_MEDIA {
            let src_dir = src_root.join(tm);
            if !src_dir.is_dir() {
                continue;
            }
            let mut dem_tm: i32 = 0;
            if let Ok(entries) = fs::read_dir(&src_dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if !path.is_file() {
                        continue;
                    }
                    let ten_file = entry.file_name().to_string_lossy().to_string();
                    let da_ton_tai = dst_root.join(tm).join(&ten_file).exists();

                    let mut item = Dictionary::new();
                    let _ = item.insert("thu_muc", GString::from(tm));
                    let _ = item.insert("ten_file", GString::from(&ten_file));
                    let _ = item.insert("da_ton_tai", da_ton_tai);

                    match kiem_tra_file_media(&path, ds_duoi) {
                        Ok(()) => {
                            tong_hop_le += 1;
                            dem_tm += 1;
                            if da_ton_tai {
                                tong_trung += 1;
                            }
                            let _ = item.insert("hop_le", true);
                            let _ = item.insert(
                                "ly_do",
                                GString::from(if da_ton_tai {
                                    "Trùng tên file"
                                } else {
                                    "Sẵn sàng"
                                }),
                            );
                        }
                        Err(e) => {
                            tong_loi += 1;
                            let _ = item.insert("hop_le", false);
                            let _ = item.insert("ly_do", GString::from(&e));
                        }
                    }
                    chi_tiet.push(&item);
                }
            }
            let _ = thong_ke_tm.insert(tm, dem_tm);
        }

        let _ = kq.insert("hop_le", tong_hop_le > 0);
        let _ = kq.insert(
            "thu_muc_thuc",
            GString::from(src_root.to_string_lossy().as_ref()),
        );
        let _ = kq.insert("tong_hop_le", tong_hop_le);
        let _ = kq.insert("tong_loi", tong_loi);
        let _ = kq.insert("tong_trung", tong_trung);
        let _ = kq.insert("thong_ke_thu_muc", thong_ke_tm);
        let _ = kq.insert("chi_tiet", chi_tiet);
        let _ = kq.insert(
            "thong_bao",
            GString::from(format!(
                "Tìm thấy {} tệp hợp lệ ({} tệp trùng tên, {} tệp lỗi/bỏ qua).",
                tong_hop_le, tong_trung, tong_loi
            )),
        );
        kq
    }

    /// Thực hiện sao chép toàn bộ tệp hợp lệ từ thư mục nguồn vào thư mục bai_hoc của ứng dụng
    #[func]
    pub fn thuc_hien_import(&self, duong_dan_nguon: GString, ghi_de: bool) -> Dictionary {
        let mut kq = Dictionary::new();
        let nguon_raw = PathBuf::from(duong_dan_nguon.to_string().trim());
        let dst_root = lay_path_bai_hoc_app();

        let Some(src_root) = tim_thu_muc_goc_hop_le(&nguon_raw) else {
            let _ = kq.insert("thanh_cong", false);
            let _ = kq.insert("thong_bao", GString::from("Thư mục nguồn không hợp lệ!"));
            return kq;
        };

        if la_cung_duong_dan(&src_root, &dst_root) {
            let _ = kq.insert("thanh_cong", false);
            let _ = kq.insert(
                "thong_bao",
                GString::from("Thư mục nguồn trùng với thư mục bai_hoc của ứng dụng!"),
            );
            return kq;
        }

        let mut da_nhap: i32 = 0;
        let mut bo_qua: i32 = 0;
        let mut so_loi: i32 = 0;
        let mut chi_tiet_loi: Array<GString> = Array::new();

        // 1. Import 6 thư mục JSON
        for &tm in THU_MUC_JSON {
            let src_dir = src_root.join(tm);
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
                    match kiem_tra_file_json(tm, &path) {
                        Ok(()) => chep_mot_tep(
                            tm,
                            &path,
                            &ten_file,
                            &dst_root,
                            ghi_de,
                            &mut da_nhap,
                            &mut bo_qua,
                            &mut so_loi,
                            &mut chi_tiet_loi,
                        ),
                        Err(e) => {
                            so_loi += 1;
                            chi_tiet_loi
                                .push(&GString::from(format!("{}/{}: {}", tm, ten_file, e)));
                        }
                    }
                }
            }
        }

        // 2. Import 3 thư mục media
        for &(tm, ds_duoi) in THU_MUC_MEDIA {
            let src_dir = src_root.join(tm);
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
                    match kiem_tra_file_media(&path, ds_duoi) {
                        Ok(()) => chep_mot_tep(
                            tm,
                            &path,
                            &ten_file,
                            &dst_root,
                            ghi_de,
                            &mut da_nhap,
                            &mut bo_qua,
                            &mut so_loi,
                            &mut chi_tiet_loi,
                        ),
                        Err(e) => {
                            so_loi += 1;
                            chi_tiet_loi
                                .push(&GString::from(format!("{}/{}: {}", tm, ten_file, e)));
                        }
                    }
                }
            }
        }

        godot_print!(
            "[QuanLyImport] Hoàn tất: nhập {}, bỏ qua {}, lỗi {}",
            da_nhap,
            bo_qua,
            so_loi
        );

        let _ = kq.insert("thanh_cong", da_nhap > 0 || (bo_qua > 0 && so_loi == 0));
        let _ = kq.insert("da_nhap", da_nhap);
        let _ = kq.insert("bo_qua", bo_qua);
        let _ = kq.insert("loi", so_loi);
        let _ = kq.insert("chi_tiet_loi", chi_tiet_loi);
        let _ = kq.insert(
            "thong_bao",
            GString::from(format!(
                "Import xong: đã chép {} tệp, bỏ qua {} tệp trùng, {} tệp lỗi.",
                da_nhap, bo_qua, so_loi
            )),
        );
        kq
    }
}

use godot::builtin::{Array, Dictionary, GString};
use godot::classes::{
    file_access::ModeFlags, Control, DirAccess, FileAccess, IControl, ProjectSettings,
};
use godot::global::{godot_print, Error};
use godot::obj::Base;
use godot::prelude::{godot_api, GodotClass};
use serde_json::{json, Map, Value};

use crate::ham_phu::lay_duong_dan_goc;

const DANH_SACH_LOAI: &[(&str, &str, &str)] = &[
    ("choi_sheet", "🎹 Chơi Sheet", "choi_sheet"),
    ("luyen_tap_sheet", "🎯 Luyện tập tách đoạn", "luyen_tap_sheet"),
    ("tim_not", "🎼 Tìm nốt", "tim_not"),
    ("nghe_va_doan_not", "👂 Nghe & đoán nốt", "nghe_va_doan_not"),
    ("xem_video", "🎬 Học qua video", "xem_video"),
    ("danh_sach", "📚 Danh mục chương", "danh_sach"),
];

fn lay_chuoi_tu_dict(dict: &Dictionary, key: &str, mac_dinh: &str) -> String {
    dict.get(key)
        .and_then(|v| v.try_to::<GString>().ok())
        .map(|s| s.to_string().trim().to_string())
        .unwrap_or_else(|| mac_dinh.to_string())
}

fn lay_f64_tu_dict(dict: &Dictionary, key: &str, mac_dinh: f64) -> f64 {
    dict.get(key)
        .and_then(|v| v.try_to::<f64>().ok())
        .unwrap_or(mac_dinh)
}

fn lay_i64_tu_dict(dict: &Dictionary, key: &str, mac_dinh: i64) -> i64 {
    dict.get(key)
        .and_then(|v| v.try_to::<i64>().ok())
        .unwrap_or(mac_dinh)
}

fn lay_bool_tu_dict(dict: &Dictionary, key: &str, mac_dinh: bool) -> bool {
    dict.get(key)
        .and_then(|v| v.try_to::<bool>().ok())
        .unwrap_or(mac_dinh)
}

fn lay_str_json(val: &Value, key: &str) -> String {
    val.get(key)
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string()
}

fn lay_f64_json(val: &Value, key: &str, mac_dinh: f64) -> f64 {
    val.get(key).and_then(|v| v.as_f64()).unwrap_or(mac_dinh)
}

fn lay_bool_json(val: &Value, key: &str, mac_dinh: bool) -> bool {
    val.get(key).and_then(|v| v.as_bool()).unwrap_or(mac_dinh)
}

fn doc_ten_hien_thi(abs_path: &str, loai: &str, fallback: &str) -> String {
    let Some(file) = FileAccess::open(abs_path, ModeFlags::READ) else {
        return fallback.to_string();
    };
    let Ok(val) = serde_json::from_str::<Value>(&file.get_as_text().to_string()) else {
        return fallback.to_string();
    };
    let key = match loai {
        "choi_sheet" => "ten_bai_hat",
        "danh_sach" => "ten_chuong",
        _ => "ten_bai_hoc",
    };
    let ten = lay_str_json(&val, key).trim().to_string();
    if ten.is_empty() {
        fallback.to_string()
    } else {
        ten
    }
}

#[derive(GodotClass)]
#[class(init, base = Control)]
pub struct QuanLyBaiHocJson {
    #[base]
    base: Base<Control>,
}

#[godot_api]
impl QuanLyBaiHocJson {
    /// Quét toàn bộ 6 thư mục con trong bai_hoc/ (tự hỗ trợ cả Editor và bản Export .exe)
    #[func]
    pub fn quet_tat_ca_bai_hoc(&self) -> Array<Dictionary> {
        let mut ket_qua_tam: Vec<(String, String, String, String, String)> = Vec::new();
        let ps = ProjectSettings::singleton();
        let goc_raw = lay_duong_dan_goc();
        let goc_abs = ps
            .globalize_path(&GString::from(&goc_raw))
            .to_string()
            .trim_end_matches(&['/', '\\'][..])
            .to_string();

        for &(ma, ten_loai, thu_muc_con) in DANH_SACH_LOAI {
            let thu_muc_abs = format!("{}/bai_hoc/{}", goc_abs, thu_muc_con);
            let Some(mut dir) = DirAccess::open(&thu_muc_abs) else {
                continue;
            };
            dir.list_dir_begin();
            loop {
                let ten_file = dir.get_next().to_string();
                if ten_file.is_empty() {
                    break;
                }
                if !dir.current_is_dir() && ten_file.to_lowercase().ends_with(".json") {
                    let abs_path = format!("{}/{}", thu_muc_abs, ten_file);
                    let ten_hien_thi = doc_ten_hien_thi(&abs_path, ma, &ten_file);
                    ket_qua_tam.push((
                        ma.to_string(),
                        ten_loai.to_string(),
                        ten_file,
                        ten_hien_thi,
                        abs_path,
                    ));
                }
            }
            dir.list_dir_end();
        }

        ket_qua_tam.sort_by(|a, b| {
            a.0.cmp(&b.0)
                .then_with(|| a.3.to_lowercase().cmp(&b.3.to_lowercase()))
        });

        let mut arr = Array::new();
        for (ma, ten_loai, ten_file, ten_hien_thi, abs_path) in ket_qua_tam {
            let mut d = Dictionary::new();
            let _ = d.insert("loai", GString::from(&ma));
            let _ = d.insert("ten_loai", GString::from(&ten_loai));
            let _ = d.insert("ten_file", GString::from(&ten_file));
            let _ = d.insert("ten_hien_thi", GString::from(&ten_hien_thi));
            let _ = d.insert("abs_path", GString::from(&abs_path));
            arr.push(&d);
        }
        arr
    }

    /// Đọc file JSON và chuẩn hóa sẵn các trường (kể cả chuỗi đa dòng) để GDScript đổ thẳng lên form
    #[func]
    pub fn doc_chi_tiet_json(&self, abs_path: GString, loai: GString) -> Dictionary {
        let mut out = Dictionary::new();
        let Some(file) = FileAccess::open(&abs_path, ModeFlags::READ) else {
            let _ = out.insert("_loi", GString::from("Không thể mở tệp JSON!"));
            return out;
        };
        let Ok(val) = serde_json::from_str::<Value>(&file.get_as_text().to_string()) else {
            let _ = out.insert("_loi", GString::from("Tệp JSON bị lỗi cú pháp!"));
            return out;
        };

        match loai.to_string().as_str() {
            "choi_sheet" => {
                let so_k1 = val
                    .get("khuong_1")
                    .and_then(|v| v.as_array())
                    .map(|a| a.len() as i64)
                    .unwrap_or(0);
                let so_k2 = val
                    .get("khuong_2")
                    .and_then(|v| v.as_array())
                    .map(|a| a.len() as i64)
                    .unwrap_or(0);
                let _ = out.insert("so_not_k1", so_k1);
                let _ = out.insert("so_not_k2", so_k2);
                let _ = out.insert("ten_bai_hat", GString::from(&lay_str_json(&val, "ten_bai_hat")));
                let _ = out.insert("tac_gia", GString::from(&lay_str_json(&val, "tac_gia")));
                let _ = out.insert(
                    "nguoi_tao_sheet",
                    GString::from(&lay_str_json(&val, "nguoi_tao_sheet")),
                );
                let vach = lay_str_json(&val, "loai_vach_nhip");
                let _ = out.insert(
                    "loai_vach_nhip",
                    GString::from(if vach.is_empty() { "4/4" } else { &vach }),
                );
                let _ = out.insert("bpm", lay_f64_json(&val, "bpm", 120.0));
                let _ = out.insert(
                    "mien_not_bat_dau_k1",
                    lay_f64_json(&val, "mien_not_bat_dau_k1", 36.0),
                );
                let _ = out.insert(
                    "mien_not_bat_dau_k2",
                    lay_f64_json(&val, "mien_not_bat_dau_k2", 24.0),
                );
                let _ = out.insert(
                    "duong_dan_nhac",
                    GString::from(&lay_str_json(&val, "duong_dan_nhac")),
                );
                let _ = out.insert(
                    "duong_dan_loi",
                    GString::from(&lay_str_json(&val, "duong_dan_loi")),
                );
                let _ = out.insert("do_tre_nhac_ms", lay_f64_json(&val, "do_tre_nhac_ms", 0.0));
                let _ = out.insert("do_tre_loi_ms", lay_f64_json(&val, "do_tre_loi_ms", 0.0));
            }
            "luyen_tap_sheet" => {
                let _ = out.insert("ten_bai_hoc", GString::from(&lay_str_json(&val, "ten_bai_hoc")));
                let _ = out.insert(
                    "duong_dan_sheet",
                    GString::from(&lay_str_json(&val, "duong_dan_sheet")),
                );
                let khuong = lay_str_json(&val, "khuong");
                let _ = out.insert(
                    "khuong",
                    GString::from(if khuong.is_empty() { "12" } else { &khuong }),
                );
                let ptg = lay_str_json(&val, "phan_thoi_gian");
                let _ = out.insert(
                    "phan_thoi_gian",
                    GString::from(if ptg.is_empty() { "0-16" } else { &ptg }),
                );
                let _ = out.insert("bpm_tuy_chinh", lay_f64_json(&val, "bpm_tuy_chinh", 90.0));
                let _ = out.insert("do_tre_nhac_ms", lay_f64_json(&val, "do_tre_nhac_ms", 0.0));
                let _ = out.insert("cho_phep_cho", lay_bool_json(&val, "cho_phep_cho", true));
                let _ = out.insert(
                    "cho_phep_am_thanh_nhip",
                    lay_bool_json(&val, "cho_phep_am_thanh_nhip", true),
                );
                let _ = out.insert(
                    "hien_thi_ten_khac",
                    lay_bool_json(&val, "hien_thi_ten_khac", true),
                );
                let _ = out.insert("to_mau_phim", lay_bool_json(&val, "to_mau_phim", true));
                let _ = out.insert("phat_nhac", lay_bool_json(&val, "phat_nhac", false));
                let _ = out.insert("phat_loi", lay_bool_json(&val, "phat_loi", false));

                let mut pairs: Vec<(f64, String, String)> = Vec::new();
                if let Some(obj) = val.get("cac_ghi_chu").and_then(|v| v.as_object()) {
                    for (k, v) in obj {
                        let num = k.parse::<f64>().unwrap_or(0.0);
                        pairs.push((num, k.clone(), v.as_str().unwrap_or("").to_string()));
                    }
                }
                pairs.sort_by(|a, b| a.0.total_cmp(&b.0));
                let txt = pairs
                    .iter()
                    .map(|(_, k, v)| format!("{} | {}", k, v))
                    .collect::<Vec<_>>()
                    .join("\n");
                let _ = out.insert("cac_ghi_chu_txt", GString::from(&txt));
            }
            "tim_not" | "nghe_va_doan_not" => {
                let _ = out.insert("ten_bai_hoc", GString::from(&lay_str_json(&val, "ten_bai_hoc")));
                let _ = out.insert("nguoi_tao", GString::from(&lay_str_json(&val, "nguoi_tao")));
                let ds_bai = val
                    .get("danh_sach_bai")
                    .and_then(|v| v.as_array())
                    .cloned()
                    .unwrap_or_default();
                let ds_gc = val
                    .get("cac_ghi_chu")
                    .and_then(|v| v.as_array())
                    .cloned()
                    .unwrap_or_default();
                let txt = ds_bai
                    .iter()
                    .enumerate()
                    .map(|(i, b)| {
                        let gc = ds_gc.get(i).and_then(|x| x.as_str()).unwrap_or("");
                        format!("{} | {}", b.as_str().unwrap_or(""), gc)
                    })
                    .collect::<Vec<_>>()
                    .join("\n");
                let _ = out.insert("cau_hoi_txt", GString::from(&txt));
            }
            "xem_video" => {
                let _ = out.insert("ten_bai_hoc", GString::from(&lay_str_json(&val, "ten_bai_hoc")));
                let _ = out.insert("nguoi_tao", GString::from(&lay_str_json(&val, "nguoi_tao")));
                let _ = out.insert(
                    "duong_dan_video",
                    GString::from(&lay_str_json(&val, "duong_dan_video")),
                );
                let txt = val
                    .get("cac_moc_thoi_gian")
                    .and_then(|v| v.as_array())
                    .map(|arr| {
                        arr.iter()
                            .map(|m| {
                                let tg = m.get("thoi_gian").and_then(|x| x.as_f64()).unwrap_or(0.0);
                                let td = m.get("tieu_de").and_then(|x| x.as_str()).unwrap_or("");
                                format!("{} | {}", tg, td)
                            })
                            .collect::<Vec<_>>()
                            .join("\n")
                    })
                    .unwrap_or_default();
                let _ = out.insert("moc_video_txt", GString::from(&txt));
            }
            "danh_sach" => {
                let _ = out.insert("ten_chuong", GString::from(&lay_str_json(&val, "ten_chuong")));
                let txt = val
                    .get("bai_hoc")
                    .and_then(|v| v.as_array())
                    .map(|arr| {
                        arr.iter()
                            .map(|b| {
                                format!(
                                    "{} | {} | {}",
                                    lay_str_json(b, "loai_bai_hoc"),
                                    lay_str_json(b, "ten_bai_hoc"),
                                    lay_str_json(b, "duong_dan")
                                )
                            })
                            .collect::<Vec<_>>()
                            .join("\n")
                    })
                    .unwrap_or_default();
                let _ = out.insert("ds_chuong_txt", GString::from(&txt));
            }
            _ => {}
        }
        out
    }

    /// Cập nhật các trường đã sửa vào tệp JSON gốc (bảo toàn nguyên vẹn khuong_1, khuong_2 và các trường ẩn)
    #[func]
    pub fn luu_chi_tiet_json(
        &self,
        abs_path: GString,
        loai: GString,
        form_data: Dictionary,
    ) -> bool {
        let Some(file_doc) = FileAccess::open(&abs_path, ModeFlags::READ) else {
            return false;
        };
        let Ok(mut val) = serde_json::from_str::<Value>(&file_doc.get_as_text().to_string()) else {
            return false;
        };
        drop(file_doc);

        let Some(obj) = val.as_object_mut() else {
            return false;
        };

        match loai.to_string().as_str() {
            "choi_sheet" => {
                obj.insert("ten_bai_hat".into(), json!(lay_chuoi_tu_dict(&form_data, "ten_bai_hat", "")));
                obj.insert("tac_gia".into(), json!(lay_chuoi_tu_dict(&form_data, "tac_gia", "")));
                obj.insert("nguoi_tao_sheet".into(), json!(lay_chuoi_tu_dict(&form_data, "nguoi_tao_sheet", "")));
                obj.insert("loai_vach_nhip".into(), json!(lay_chuoi_tu_dict(&form_data, "loai_vach_nhip", "4/4")));
                obj.insert("bpm".into(), json!(lay_f64_tu_dict(&form_data, "bpm", 120.0)));
                obj.insert("mien_not_bat_dau_k1".into(), json!(lay_i64_tu_dict(&form_data, "mien_not_bat_dau_k1", 36)));
                obj.insert("mien_not_bat_dau_k2".into(), json!(lay_i64_tu_dict(&form_data, "mien_not_bat_dau_k2", 24)));
                obj.insert("duong_dan_nhac".into(), json!(lay_chuoi_tu_dict(&form_data, "duong_dan_nhac", "")));
                obj.insert("duong_dan_loi".into(), json!(lay_chuoi_tu_dict(&form_data, "duong_dan_loi", "")));
                obj.insert("do_tre_nhac_ms".into(), json!(lay_f64_tu_dict(&form_data, "do_tre_nhac_ms", 0.0)));
                obj.insert("do_tre_loi_ms".into(), json!(lay_f64_tu_dict(&form_data, "do_tre_loi_ms", 0.0)));
            }
            "luyen_tap_sheet" => {
                obj.insert("ten_bai_hoc".into(), json!(lay_chuoi_tu_dict(&form_data, "ten_bai_hoc", "")));
                obj.insert("duong_dan_sheet".into(), json!(lay_chuoi_tu_dict(&form_data, "duong_dan_sheet", "")));
                obj.insert("khuong".into(), json!(lay_chuoi_tu_dict(&form_data, "khuong", "12")));
                obj.insert("phan_thoi_gian".into(), json!(lay_chuoi_tu_dict(&form_data, "phan_thoi_gian", "0-16")));
                obj.insert("bpm_tuy_chinh".into(), json!(lay_f64_tu_dict(&form_data, "bpm_tuy_chinh", 90.0)));
                obj.insert("do_tre_nhac_ms".into(), json!(lay_f64_tu_dict(&form_data, "do_tre_nhac_ms", 0.0)));
                obj.insert("cho_phep_cho".into(), json!(lay_bool_tu_dict(&form_data, "cho_phep_cho", true)));
                obj.insert("cho_phep_am_thanh_nhip".into(), json!(lay_bool_tu_dict(&form_data, "cho_phep_am_thanh_nhip", true)));
                obj.insert("hien_thi_ten_khac".into(), json!(lay_bool_tu_dict(&form_data, "hien_thi_ten_khac", true)));
                obj.insert("to_mau_phim".into(), json!(lay_bool_tu_dict(&form_data, "to_mau_phim", true)));
                obj.insert("phat_nhac".into(), json!(lay_bool_tu_dict(&form_data, "phat_nhac", false)));
                obj.insert("phat_loi".into(), json!(lay_bool_tu_dict(&form_data, "phat_loi", false)));

                let mut gc_map = Map::new();
                for dong in lay_chuoi_tu_dict(&form_data, "cac_ghi_chu_txt", "").lines() {
                    if let Some((k, v)) = dong.split_once('|') {
                        let key = k.trim();
                        if !key.is_empty() {
                            gc_map.insert(key.to_string(), json!(v.trim()));
                        }
                    }
                }
                obj.insert("cac_ghi_chu".into(), Value::Object(gc_map));
            }
            "tim_not" | "nghe_va_doan_not" => {
                obj.insert("ten_bai_hoc".into(), json!(lay_chuoi_tu_dict(&form_data, "ten_bai_hoc", "")));
                obj.insert("nguoi_tao".into(), json!(lay_chuoi_tu_dict(&form_data, "nguoi_tao", "")));

                let mut ds_bai = Vec::new();
                let mut ds_gc = Vec::new();
                for dong in lay_chuoi_tu_dict(&form_data, "cau_hoi_txt", "").lines() {
                    let s = dong.trim();
                    if s.is_empty() {
                        continue;
                    }
                    if let Some((bai, gc)) = s.split_once('|') {
                        ds_bai.push(json!(bai.trim()));
                        ds_gc.push(json!(gc.trim()));
                    } else {
                        ds_bai.push(json!(s));
                        ds_gc.push(json!(""));
                    }
                }
                obj.insert("danh_sach_bai".into(), Value::Array(ds_bai));
                obj.insert("cac_ghi_chu".into(), Value::Array(ds_gc));
            }
            "xem_video" => {
                obj.insert("ten_bai_hoc".into(), json!(lay_chuoi_tu_dict(&form_data, "ten_bai_hoc", "")));
                obj.insert("nguoi_tao".into(), json!(lay_chuoi_tu_dict(&form_data, "nguoi_tao", "")));
                obj.insert("duong_dan_video".into(), json!(lay_chuoi_tu_dict(&form_data, "duong_dan_video", "")));

                let mut mocs = Vec::new();
                for dong in lay_chuoi_tu_dict(&form_data, "moc_video_txt", "").lines() {
                    if let Some((tg_str, td)) = dong.split_once('|') {
                        if let Ok(tg) = tg_str.trim().parse::<f64>() {
                            mocs.push(json!({ "thoi_gian": tg, "tieu_de": td.trim() }));
                        }
                    }
                }
                obj.insert("cac_moc_thoi_gian".into(), Value::Array(mocs));
            }
            "danh_sach" => {
                obj.insert("ten_chuong".into(), json!(lay_chuoi_tu_dict(&form_data, "ten_chuong", "")));
                let mut ds = Vec::new();
                for dong in lay_chuoi_tu_dict(&form_data, "ds_chuong_txt", "").lines() {
                    let parts: Vec<&str> = dong.splitn(3, '|').collect();
                    if parts.len() == 3 {
                        ds.push(json!({
                            "loai_bai_hoc": parts[0].trim(),
                            "ten_bai_hoc": parts[1].trim(),
                            "duong_dan": parts[2].trim(),
                        }));
                    }
                }
                obj.insert("bai_hoc".into(), Value::Array(ds));
            }
            _ => return false,
        }

        match serde_json::to_string_pretty(&val) {
            Ok(noi_dung) => {
                if let Some(mut file_ghi) = FileAccess::open(&abs_path, ModeFlags::WRITE) {
                    file_ghi.store_string(&noi_dung);
                    godot_print!("Đã lưu JSON tại: {}", abs_path);
                    true
                } else {
                    false
                }
            }
            Err(e) => {
                godot_print!("Lỗi đóng gói JSON: {}", e);
                false
            }
        }
    }

    /// Xóa vĩnh viễn tệp bài học JSON trên ổ đĩa
    #[func]
    pub fn xoa_file_json(&self, abs_path: GString) -> bool {
        DirAccess::remove_absolute(&abs_path) == Error::OK
    }
}

#[godot_api]
impl IControl for QuanLyBaiHocJson {
    fn ready(&mut self) {
        godot_print!("Ready QuanLyBaiHocJson (Rust)");
    }
}

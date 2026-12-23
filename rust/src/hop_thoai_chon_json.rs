use std::collections::HashMap;

use godot::builtin::{Callable, Color, GString, Side, Variant, Vector2};
use godot::classes::control::{CursorShape, LayoutPreset, MouseFilter, SizeFlags};
use godot::classes::file_access::ModeFlags;
use godot::classes::{
    Button, ColorRect, Control, DirAccess, FileAccess, HBoxContainer, HSeparator, IControl,
    InputEvent, InputEventKey, InputEventMouseButton, ItemList, Label, LineEdit, OptionButton,
    Panel, ProjectSettings, StyleBoxFlat, TranslationServer, VBoxContainer,
};
use godot::global::{Key, MouseButton};
use godot::meta::ToGodot;
use godot::obj::{Base, Gd, NewAlloc, NewGd, WithBaseField};
use godot::prelude::{godot_api, GodotClass};
use serde_json::Value;

use crate::doc_sheet_json::ChuongJson;
use crate::ham_phu::lay_duong_dan_goc;

const MA_KHONG_THUOC_CHUONG: &str = "__KHONG_CHUONG__";

#[derive(Clone, Debug)]
struct MucJson {
    ten_hien_thi: String,
    ten_file: String,
    duong_dan: String,
    mo_ta_ngan: String,
    cac_chuong: Vec<String>,
    tu_khoa_tim_kiem: String,
}

fn bo_dau_tieng_viet(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for c in input.to_lowercase().chars() {
        let mapped = match c {
            'à' | 'á' | 'ạ' | 'ả' | 'ã' | 'â' | 'ầ' | 'ấ' | 'ậ' | 'ẩ' | 'ẫ' | 'ă' | 'ằ' | 'ắ'
            | 'ặ' | 'ẳ' | 'ẵ' => 'a',
            'è' | 'é' | 'ẹ' | 'ẻ' | 'ẽ' | 'ê' | 'ề' | 'ế' | 'ệ' | 'ể' | 'ễ' => 'e',
            'ì' | 'í' | 'ị' | 'ỉ' | 'ĩ' => 'i',
            'ò' | 'ó' | 'ọ' | 'ỏ' | 'õ' | 'ô' | 'ồ' | 'ố' | 'ộ' | 'ổ' | 'ỗ' | 'ơ' | 'ờ' | 'ớ'
            | 'ợ' | 'ở' | 'ỡ' => 'o',
            'ù' | 'ú' | 'ụ' | 'ủ' | 'ũ' | 'ư' | 'ừ' | 'ứ' | 'ự' | 'ử' | 'ữ' => 'u',
            'ỳ' | 'ý' | 'ỵ' | 'ỷ' | 'ỹ' => 'y',
            'đ' => 'd',
            'ü' => 'u',
            _ => c,
        };
        out.push(mapped);
    }
    out
}

/// Chuẩn hóa đường dẫn về phần hậu tố sau `bai_hoc/` (chữ thường, dùng `/`) để ghép chuẩn giữa Editor và bản Export
fn khoa_duong_dan_bai_hoc(path: &str) -> String {
    let chuan = path.trim().replace('\\', "/").to_lowercase();
    if let Some(pos) = chuan.find("bai_hoc/") {
        return chuan[pos + "bai_hoc/".len()..].to_string();
    }
    chuan.trim_start_matches("res://").to_string()
}

fn dich(key: &str, mac_dinh: &str) -> String {
    let tr = TranslationServer::singleton().translate(key).to_string();
    if tr.is_empty() || tr == key {
        mac_dinh.to_string()
    } else {
        tr
    }
}

fn them_chuong_vao_map(map: &mut HashMap<String, Vec<String>>, key: String, ten_chuong: &str) {
    if key.is_empty() || ten_chuong.trim().is_empty() {
        return;
    }
    let entry = map.entry(key).or_default();
    if !entry.iter().any(|c| c == ten_chuong) {
        entry.push(ten_chuong.to_string());
    }
}

/// Quét `bai_hoc/danh_sach/*.json` để biết từng tệp bài học thuộc những chương nào
fn quet_anh_xa_chuong(goc_du_an: &str, goc_abs: &str) -> (Vec<String>, HashMap<String, Vec<String>>) {
    let mut ds_ten_chuong: Vec<String> = Vec::new();
    let mut anh_xa: HashMap<String, Vec<String>> = HashMap::new();

    let thu_muc_ds_abs = format!("{}/bai_hoc/danh_sach", goc_abs);
    let Some(mut dir) = DirAccess::open(&thu_muc_ds_abs) else {
        return (ds_ten_chuong, anh_xa);
    };

    let mut cac_file: Vec<String> = Vec::new();
    dir.list_dir_begin();
    loop {
        let fname = dir.get_next().to_string();
        if fname.is_empty() {
            break;
        }
        if !dir.current_is_dir() && fname.to_lowercase().ends_with(".json") {
            cac_file.push(fname);
        }
    }
    dir.list_dir_end();
    cac_file.sort();

    for fname in cac_file {
        let abs_path = format!("{}/{}", thu_muc_ds_abs, fname);
        let Some(file) = FileAccess::open(&abs_path, ModeFlags::READ) else {
            continue;
        };
        let Ok(chuong) = serde_json::from_str::<ChuongJson>(&file.get_as_text().to_string()) else {
            continue;
        };
        let ten_chuong = if chuong.ten_chuong.trim().is_empty() {
            fname.clone()
        } else {
            chuong.ten_chuong.trim().to_string()
        };
        if !ds_ten_chuong.iter().any(|c| c == &ten_chuong) {
            ds_ten_chuong.push(ten_chuong.clone());
        }

        for bai in &chuong.bai_hoc {
            let key = khoa_duong_dan_bai_hoc(&bai.duong_dan);
            them_chuong_vao_map(&mut anh_xa, key.clone(), &ten_chuong);

            // Nếu là bài luyện tập, gắn luôn tên chương cho bản nhạc gốc mà nó tham chiếu
            if key.starts_with("luyen_tap_sheet/") {
                let lt_path = format!("{}bai_hoc/{}", goc_du_an, key);
                let txt = FileAccess::get_file_as_string(&lt_path).to_string();
                if let Ok(val) = serde_json::from_str::<Value>(&txt) {
                    if let Some(sheet_path) = val.get("duong_dan_sheet").and_then(|v| v.as_str()) {
                        let sheet_key = khoa_duong_dan_bai_hoc(sheet_path);
                        them_chuong_vao_map(&mut anh_xa, sheet_key, &ten_chuong);
                    }
                }
            }
        }
    }

    (ds_ten_chuong, anh_xa)
}

fn doc_thong_tin_muc_json(
    abs_path: &str,
    duong_dan_tra_ve: String,
    ten_file: String,
    loai: &str,
    anh_xa_chuong: &HashMap<String, Vec<String>>,
) -> MucJson {
    let mut ten_hien_thi = ten_file.clone();
    let mut mo_ta_ngan = String::new();

    if let Some(file) = FileAccess::open(abs_path, ModeFlags::READ) {
        if let Ok(val) = serde_json::from_str::<Value>(&file.get_as_text().to_string()) {
            let key_ten = match loai {
                "choi_sheet" => "ten_bai_hat",
                "danh_sach" => "ten_chuong",
                _ => "ten_bai_hoc",
            };
            if let Some(s) = val.get(key_ten).and_then(|v| v.as_str()) {
                let trimmed = s.trim();
                if !trimmed.is_empty() {
                    ten_hien_thi = trimmed.to_string();
                }
            }

            mo_ta_ngan = match loai {
                "choi_sheet" => {
                    let bpm = val.get("bpm").and_then(|v| v.as_f64()).unwrap_or(0.0);
                    let k1 = val
                        .get("khuong_1")
                        .and_then(|v| v.as_array())
                        .map(|a| a.len())
                        .unwrap_or(0);
                    let k2 = val
                        .get("khuong_2")
                        .and_then(|v| v.as_array())
                        .map(|a| a.len())
                        .unwrap_or(0);
                    let tac_gia = val
                        .get("tac_gia")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .trim();
                    let mut phan = Vec::new();
                    if !tac_gia.is_empty() {
                        phan.push(tac_gia.to_string());
                    }
                    if bpm > 0.0 {
                        phan.push(format!("{:.0} BPM", bpm));
                    }
                    phan.push(format!("{} {}", k1 + k2, dich("JSONPICKER_UNIT_NOTES", "nốt")));
                    phan.join(" • ")
                }
                "luyen_tap_sheet" => {
                    let khuong = val.get("khuong").and_then(|v| v.as_str()).unwrap_or("12");
                    let nhan_tay = match khuong {
                        "1" => dich("JSONPICKER_HAND_RIGHT", "Tay phải"),
                        "2" => dich("JSONPICKER_HAND_LEFT", "Tay trái"),
                        _ => dich("JSONPICKER_HAND_BOTH", "Hai tay"),
                    };
                    let tg = val
                        .get("phan_thoi_gian")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .trim();
                    if tg.is_empty() {
                        nhan_tay
                    } else {
                        format!("{} • {} {}", nhan_tay, dich("JSONPICKER_BEATS", "Nhịp"), tg)
                    }
                }
                "tim_not" => {
                    let so_buoc = val
                        .get("danh_sach_bai")
                        .and_then(|v| v.as_array())
                        .map(|a| a.len())
                        .unwrap_or(0);
                    format!("{} {}", so_buoc, dich("JSONPICKER_UNIT_STEPS", "bước"))
                }
                "nghe_va_doan_not" => {
                    let so_cau = val
                        .get("danh_sach_bai")
                        .and_then(|v| v.as_array())
                        .map(|a| a.len())
                        .unwrap_or(0);
                    format!("{} {}", so_cau, dich("JSONPICKER_UNIT_QUESTIONS", "câu"))
                }
                "xem_video" => {
                    let so_moc = val
                        .get("cac_moc_thoi_gian")
                        .and_then(|v| v.as_array())
                        .map(|a| a.len())
                        .unwrap_or(0);
                    format!("{} {}", so_moc, dich("JSONPICKER_UNIT_MARKERS", "mốc"))
                }
                "danh_sach" => {
                    let so_bai = val
                        .get("bai_hoc")
                        .and_then(|v| v.as_array())
                        .map(|a| a.len())
                        .unwrap_or(0);
                    format!("{} {}", so_bai, dich("JSONPICKER_UNIT_LESSONS", "bài học"))
                }
                _ => String::new(),
            };
        }
    }

    let khoa = khoa_duong_dan_bai_hoc(&duong_dan_tra_ve);
    let cac_chuong = if loai == "danh_sach" {
        Vec::new()
    } else {
        anh_xa_chuong.get(&khoa).cloned().unwrap_or_default()
    };

    let tu_khoa_tim_kiem = bo_dau_tieng_viet(&format!(
        "{} {} {} {}",
        ten_hien_thi,
        cac_chuong.join(" "),
        mo_ta_ngan,
        ten_file
    ));

    MucJson {
        ten_hien_thi,
        ten_file,
        duong_dan: duong_dan_tra_ve,
        mo_ta_ngan,
        cac_chuong,
        tu_khoa_tim_kiem,
    }
}

fn bieu_tuong_loai(loai: &str) -> &'static str {
    match loai {
        "choi_sheet" => "🎹",
        "luyen_tap_sheet" => "🎯",
        "tim_not" => "🎼",
        "nghe_va_doan_not" => "👂",
        "xem_video" => "🎬",
        "danh_sach" => "📚",
        _ => "📄",
    }
}

fn tieu_de_theo_loai(loai: &str) -> String {
    match loai {
        "choi_sheet" => dich("JSONPICKER_TITLE_SHEET", "🎹 Chọn bản nhạc để mở"),
        "luyen_tap_sheet" => dich("JSONPICKER_TITLE_PRACTICE", "🎯 Chọn bài luyện tập để mở"),
        "tim_not" => dich("JSONPICKER_TITLE_FIND", "🎼 Chọn bài tìm nốt để mở"),
        "nghe_va_doan_not" => dich("JSONPICKER_TITLE_LISTEN", "👂 Chọn bài nghe đoán nốt để mở"),
        "xem_video" => dich("JSONPICKER_TITLE_VIDEO", "🎬 Chọn bài học video để mở"),
        "danh_sach" => dich("JSONPICKER_TITLE_CHAPTER", "📚 Chọn chương để mở"),
        _ => dich("JSONPICKER_TITLE_DEFAULT", "📂 Chọn tệp bài học"),
    }
}

#[derive(GodotClass)]
#[class(base = Control)]
pub struct HopThoaiChonJson {
    #[base]
    base: Base<Control>,

    loai_hien_tai: String,
    muc_dich_hien_tai: String,
    da_xay_ui: bool,

    tat_ca_muc: Vec<MucJson>,
    chi_so_dang_hien: Vec<usize>,
    cac_ten_chuong_loc: Vec<String>,

    tieu_de_lbl: Option<Gd<Label>>,
    dem_muc_lbl: Option<Gd<Label>>,
    tim_kiem_input: Option<Gd<LineEdit>>,
    loc_chuong_opt: Option<Gd<OptionButton>>,
    danh_sach_list: Option<Gd<ItemList>>,
    thong_tin_chon_lbl: Option<Gd<Label>>,
    nut_mo: Option<Gd<Button>>,
    nut_duyet_tep: Option<Gd<Button>>,
    nut_lam_moi: Option<Gd<Button>>,
    nut_huy: Option<Gd<Button>>,
}

#[godot_api]
impl HopThoaiChonJson {
    #[signal]
    fn da_chon_file(duong_dan: GString, muc_dich: GString);

    #[signal]
    fn yeu_cau_duyet_tep(muc_dich: GString);

    fn dam_bao_ui(&mut self) {
        if self.da_xay_ui {
            return;
        }
        self.da_xay_ui = true;

        {
            let mut base = self.base_mut();
            base.set_name("HopThoaiChonJson");
            base.set_anchors_and_offsets_preset(LayoutPreset::FULL_RECT);
            base.set_z_index(250);
            base.set_mouse_filter(MouseFilter::STOP);
            base.set_process_input(true);
        }

        let obj = self.to_gd();

        // Lớp nền tối mờ toàn màn hình
        let mut nen_mo = ColorRect::new_alloc();
        nen_mo.set_name("NenMo");
        nen_mo.set_anchors_and_offsets_preset(LayoutPreset::FULL_RECT);
        nen_mo.set_color(Color::from_rgba(0.01, 0.05, 0.10, 0.72));
        nen_mo.set_mouse_filter(MouseFilter::STOP);
        nen_mo.connect(
            "gui_input",
            &Callable::from_object_method(&obj, "_khi_click_nen_mo"),
        );
        self.base_mut().add_child(&nen_mo);

        // Khung hộp thoại chính ở giữa màn hình
        let mut khung = Panel::new_alloc();
        khung.set_name("KhungHopThoai");
        khung.set_anchor(Side::LEFT, 0.14);
        khung.set_anchor(Side::TOP, 0.11);
        khung.set_anchor(Side::RIGHT, 0.86);
        khung.set_anchor(Side::BOTTOM, 0.89);
        khung.set_offset(Side::LEFT, 0.0);
        khung.set_offset(Side::TOP, 0.0);
        khung.set_offset(Side::RIGHT, 0.0);
        khung.set_offset(Side::BOTTOM, 0.0);

        let mut panel_style = StyleBoxFlat::new_gd();
        panel_style.set_bg_color(Color::from_rgba(0.05, 0.16, 0.28, 0.98));
        panel_style.set_border_width_all(2);
        panel_style.set_border_color(Color::from_rgba(0.45, 0.84, 1.0, 0.92));
        panel_style.set_corner_radius_all(16);
        panel_style.set_shadow_color(Color::from_rgba(0.0, 0.0, 0.0, 0.55));
        panel_style.set_shadow_size(24);
        khung.add_theme_stylebox_override("panel", &panel_style);

        let mut vbox = VBoxContainer::new_alloc();
        vbox.set_name("VBox");
        vbox.set_anchors_and_offsets_preset(LayoutPreset::FULL_RECT);
        vbox.set_offset(Side::LEFT, 24.0);
        vbox.set_offset(Side::TOP, 20.0);
        vbox.set_offset(Side::RIGHT, -24.0);
        vbox.set_offset(Side::BOTTOM, -20.0);
        vbox.add_theme_constant_override("separation", 14);

        // 1. Hàng tiêu đề
        let mut hang_tieu_de = HBoxContainer::new_alloc();
        hang_tieu_de.add_theme_constant_override("separation", 12);

        let mut tieu_de: Gd<Label> = Label::new_alloc();
        tieu_de.set_h_size_flags(SizeFlags::EXPAND_FILL);
        tieu_de.add_theme_font_size_override("font_size", 24);
        tieu_de.add_theme_color_override("font_color", Color::from_rgba(0.96, 0.99, 1.0, 1.0));
        hang_tieu_de.add_child(&tieu_de);

        let mut dem_lbl = Label::new_alloc();
        dem_lbl.add_theme_font_size_override("font_size", 16);
        dem_lbl.add_theme_color_override("font_color", Color::from_rgba(0.65, 0.88, 1.0, 1.0));
        hang_tieu_de.add_child(&dem_lbl);

        let mut nut_dong = Button::new_alloc();
        nut_dong.set_text("✖");
        nut_dong.set_custom_minimum_size(Vector2::new(42.0, 40.0));
        nut_dong.set_default_cursor_shape(CursorShape::POINTING_HAND);
        nut_dong.set_theme_type_variation("BtnRed");
        nut_dong.add_theme_font_size_override("font_size", 18);
        nut_dong.connect("pressed", &Callable::from_object_method(&obj, "dong"));
        hang_tieu_de.add_child(&nut_dong);

        vbox.add_child(&hang_tieu_de);

        let sep_top = HSeparator::new_alloc();
        vbox.add_child(&sep_top);

        // 2. Hàng tìm kiếm + lọc theo chương
        let mut hang_loc = HBoxContainer::new_alloc();
        hang_loc.add_theme_constant_override("separation", 12);

        let mut tim_input = LineEdit::new_alloc();
        tim_input.set_h_size_flags(SizeFlags::EXPAND_FILL);
        tim_input.set_custom_minimum_size(Vector2::new(220.0, 44.0));
        tim_input.set_clear_button_enabled(true);
        tim_input.add_theme_font_size_override("font_size", 17);
        tim_input.connect(
            "text_changed",
            &Callable::from_object_method(&obj, "_khi_doi_tu_khoa"),
        );
        tim_input.connect(
            "text_submitted",
            &Callable::from_object_method(&obj, "_khi_nhan_enter_tim_kiem"),
        );
        hang_loc.add_child(&tim_input);

        let mut loc_chuong = OptionButton::new_alloc();
        loc_chuong.set_custom_minimum_size(Vector2::new(280.0, 44.0));
        loc_chuong.set_default_cursor_shape(CursorShape::POINTING_HAND);
        loc_chuong.add_theme_font_size_override("font_size", 16);
        loc_chuong.connect(
            "item_selected",
            &Callable::from_object_method(&obj, "_khi_doi_loc_chuong"),
        );
        hang_loc.add_child(&loc_chuong);

        vbox.add_child(&hang_loc);

        // 3. Danh sách bài học / chương
        let mut danh_sach = ItemList::new_alloc();
        danh_sach.set_v_size_flags(SizeFlags::EXPAND_FILL);
        danh_sach.set_h_size_flags(SizeFlags::EXPAND_FILL);
        danh_sach.add_theme_font_size_override("font_size", 18);
        danh_sach.add_theme_constant_override("v_separation", 8);
        danh_sach.connect(
            "item_selected",
            &Callable::from_object_method(&obj, "_khi_chon_dong"),
        );
        danh_sach.connect(
            "item_activated",
            &Callable::from_object_method(&obj, "_khi_kich_dup_dong"),
        );
        vbox.add_child(&danh_sach);

        // 4. Dòng thông tin tệp đang chọn
        let mut thong_tin_lbl = Label::new_alloc();
        thong_tin_lbl.add_theme_font_size_override("font_size", 15);
        thong_tin_lbl.add_theme_color_override("font_color", Color::from_rgba(0.74, 0.90, 1.0, 0.95));
        vbox.add_child(&thong_tin_lbl);

        // 5. Hàng nút điều khiển phía dưới
        let mut hang_nut = HBoxContainer::new_alloc();
        hang_nut.add_theme_constant_override("separation", 12);

        let mut nut_duyet = Button::new_alloc();
        nut_duyet.set_custom_minimum_size(Vector2::new(175.0, 44.0));
        nut_duyet.set_default_cursor_shape(CursorShape::POINTING_HAND);
        nut_duyet.add_theme_font_size_override("font_size", 16);
        nut_duyet.connect(
            "pressed",
            &Callable::from_object_method(&obj, "_khi_bam_duyet_tep"),
        );
        hang_nut.add_child(&nut_duyet);

        let mut nut_lam_moi = Button::new_alloc();
        nut_lam_moi.set_custom_minimum_size(Vector2::new(130.0, 44.0));
        nut_lam_moi.set_default_cursor_shape(CursorShape::POINTING_HAND);
        nut_lam_moi.add_theme_font_size_override("font_size", 16);
        nut_lam_moi.connect(
            "pressed",
            &Callable::from_object_method(&obj, "lam_moi_danh_sach"),
        );
        hang_nut.add_child(&nut_lam_moi);

        let mut dem_trong = Control::new_alloc();
        dem_trong.set_h_size_flags(SizeFlags::EXPAND_FILL);
        hang_nut.add_child(&dem_trong);

        let mut nut_huy = Button::new_alloc();
        nut_huy.set_custom_minimum_size(Vector2::new(120.0, 44.0));
        nut_huy.set_default_cursor_shape(CursorShape::POINTING_HAND);
        nut_huy.add_theme_font_size_override("font_size", 17);
        nut_huy.connect("pressed", &Callable::from_object_method(&obj, "dong"));
        hang_nut.add_child(&nut_huy);

        let mut nut_mo = Button::new_alloc();
        nut_mo.set_custom_minimum_size(Vector2::new(165.0, 44.0));
        nut_mo.set_default_cursor_shape(CursorShape::POINTING_HAND);
        nut_mo.set_theme_type_variation("BtnGreen");
        nut_mo.add_theme_font_size_override("font_size", 17);
        nut_mo.connect(
            "pressed",
            &Callable::from_object_method(&obj, "_khi_bam_mo"),
        );
        hang_nut.add_child(&nut_mo);

        vbox.add_child(&hang_nut);
        khung.add_child(&vbox);
        self.base_mut().add_child(&khung);

        self.tieu_de_lbl = Some(tieu_de);
        self.dem_muc_lbl = Some(dem_lbl);
        self.tim_kiem_input = Some(tim_input);
        self.loc_chuong_opt = Some(loc_chuong);
        self.danh_sach_list = Some(danh_sach);
        self.thong_tin_chon_lbl = Some(thong_tin_lbl);
        self.nut_mo = Some(nut_mo);
        self.nut_duyet_tep = Some(nut_duyet);
        self.nut_lam_moi = Some(nut_lam_moi);
        self.nut_huy = Some(nut_huy);
    }

    fn cap_nhat_nhan_ngon_ngu(&mut self) {
        if let Some(lbl) = self.tieu_de_lbl.as_mut() {
            lbl.set_text(&tieu_de_theo_loai(&self.loai_hien_tai));
        }
        if let Some(inp) = self.tim_kiem_input.as_mut() {
            let ph = if self.loai_hien_tai == "danh_sach" {
                dich("JSONPICKER_SEARCH_CHAPTER", "🔍 Tìm theo tên chương hoặc tên tệp...")
            } else {
                dich(
                    "JSONPICKER_SEARCH_LESSON",
                    "🔍 Tìm theo tên bài học, tên chương hoặc tên tệp...",
                )
            };
            inp.set_placeholder(&ph);
        }
        if let Some(btn) = self.nut_duyet_tep.as_mut() {
            btn.set_text(&dich("JSONPICKER_BROWSE_FILE", "📁 Duyệt tệp khác..."));
        }
        if let Some(btn) = self.nut_lam_moi.as_mut() {
            btn.set_text(&dich("JSONPICKER_REFRESH", "↺ Làm mới"));
        }
        if let Some(btn) = self.nut_huy.as_mut() {
            btn.set_text(&dich("JSONPICKER_CANCEL", "Hủy"));
        }
        if let Some(btn) = self.nut_mo.as_mut() {
            btn.set_text(&dich("JSONPICKER_OPEN_SELECTED", "✔ Mở đã chọn"));
        }
    }

    #[func]
    pub fn mo_chon(&mut self, loai: GString, muc_dich: GString) {
        self.dam_bao_ui();
        self.loai_hien_tai = loai.to_string();
        self.muc_dich_hien_tai = muc_dich.to_string();

        self.cap_nhat_nhan_ngon_ngu();

        if let Some(inp) = self.tim_kiem_input.as_mut() {
            inp.set_text("");
        }

        self.lam_moi_danh_sach();

        {
            let mut base = self.base_mut();
            base.set_visible(true);
            base.move_to_front();
        }
        if let Some(inp) = self.tim_kiem_input.as_mut() {
            if inp.is_inside_tree() {
                inp.grab_focus();
            }
        }
    }

    #[func]
    pub fn dong(&mut self) {
        self.base_mut().set_visible(false);
    }

    #[func]
    pub fn lam_moi_danh_sach(&mut self) {
        let goc_raw = lay_duong_dan_goc();
        let goc_abs = ProjectSettings::singleton()
            .globalize_path(&GString::from(&goc_raw))
            .to_string()
            .trim_end_matches(&['/', '\\'][..])
            .to_string();

        let (ds_chuong, anh_xa_chuong) = if self.loai_hien_tai == "danh_sach" {
            (Vec::new(), HashMap::new())
        } else {
            quet_anh_xa_chuong(&goc_raw, &goc_abs)
        };

        self.tat_ca_muc.clear();
        let thu_muc_abs = format!("{}/bai_hoc/{}", goc_abs, self.loai_hien_tai);
        if let Some(mut dir) = DirAccess::open(&thu_muc_abs) {
            dir.list_dir_begin();
            loop {
                let fname = dir.get_next().to_string();
                if fname.is_empty() {
                    break;
                }
                if !dir.current_is_dir() && fname.to_lowercase().ends_with(".json") {
                    let abs_path = format!("{}/{}", thu_muc_abs, fname);
                    let duong_dan_tra_ve =
                        format!("{}bai_hoc/{}/{}", goc_raw, self.loai_hien_tai, fname);
                    let muc = doc_thong_tin_muc_json(
                        &abs_path,
                        duong_dan_tra_ve,
                        fname,
                        &self.loai_hien_tai,
                        &anh_xa_chuong,
                    );
                    self.tat_ca_muc.push(muc);
                }
            }
            dir.list_dir_end();
        }

        self.tat_ca_muc.sort_by(|a, b| {
            let ca = a.cac_chuong.first().map(|s| s.as_str()).unwrap_or("~");
            let cb = b.cac_chuong.first().map(|s| s.as_str()).unwrap_or("~");
            bo_dau_tieng_viet(ca)
                .cmp(&bo_dau_tieng_viet(cb))
                .then_with(|| bo_dau_tieng_viet(&a.ten_hien_thi).cmp(&bo_dau_tieng_viet(&b.ten_hien_thi)))
        });

        // Xây lại dropdown lọc theo chương
        self.cac_ten_chuong_loc.clear();
        if let Some(opt) = self.loc_chuong_opt.as_mut() {
            opt.clear();
            let hien_loc_chuong = self.loai_hien_tai != "danh_sach";
            opt.set_visible(hien_loc_chuong);
            if hien_loc_chuong {
                opt.add_item(&dich("JSONPICKER_ALL_CHAPTERS", "📚 Tất cả chương"));
                for ten_c in &ds_chuong {
                    opt.add_item(ten_c);
                    self.cac_ten_chuong_loc.push(ten_c.clone());
                }
                let co_bai_le = self.tat_ca_muc.iter().any(|m| m.cac_chuong.is_empty());
                if co_bai_le {
                    opt.add_item(&dich("JSONPICKER_NO_CHAPTER", "📄 Chưa thuộc chương nào"));
                    self.cac_ten_chuong_loc.push(MA_KHONG_THUOC_CHUONG.to_string());
                }
                opt.select(0);
            }
        }

        self.loc_va_hien_thi();
    }

    fn loc_va_hien_thi(&mut self) {
        let tu_khoa_goc = self
            .tim_kiem_input
            .as_ref()
            .map(|i| i.get_text().to_string())
            .unwrap_or_default();
        let tu_khoa = bo_dau_tieng_viet(tu_khoa_goc.trim());

        let loc_chuong_idx = self
            .loc_chuong_opt
            .as_ref()
            .filter(|o| o.is_visible())
            .map(|o| o.get_selected())
            .unwrap_or(0);
        let chuong_chon: Option<&str> = if loc_chuong_idx > 0 {
            self.cac_ten_chuong_loc
                .get((loc_chuong_idx - 1) as usize)
                .map(|s| s.as_str())
        } else {
            None
        };

        self.chi_so_dang_hien.clear();
        let icon = bieu_tuong_loai(&self.loai_hien_tai);

        if let Some(list) = self.danh_sach_list.as_mut() {
            list.clear();
            for (real_idx, muc) in self.tat_ca_muc.iter().enumerate() {
                if let Some(ten_c) = chuong_chon {
                    if ten_c == MA_KHONG_THUOC_CHUONG {
                        if !muc.cac_chuong.is_empty() {
                            continue;
                        }
                    } else if !muc.cac_chuong.iter().any(|c| c == ten_c) {
                        continue;
                    }
                }

                if !tu_khoa.is_empty() && !muc.tu_khoa_tim_kiem.contains(&tu_khoa) {
                    continue;
                }

                let mut dong = format!("{}  {}", icon, muc.ten_hien_thi);
                if !muc.cac_chuong.is_empty() {
                    dong.push_str(&format!("   [{}]", muc.cac_chuong.join(", ")));
                }
                if !muc.mo_ta_ngan.is_empty() {
                    dong.push_str(&format!("   •   {}", muc.mo_ta_ngan));
                }
                dong.push_str(&format!("   ({})", muc.ten_file));

                let ui_idx = list.add_item(&dong);
                list.set_item_metadata(ui_idx, &Variant::from(real_idx as i32));

                let tip = if muc.cac_chuong.is_empty() {
                    format!("{}\n{}\n{}", muc.ten_hien_thi, muc.mo_ta_ngan, muc.duong_dan)
                } else {
                    format!(
                        "{}\n{}: {}\n{}\n{}",
                        muc.ten_hien_thi,
                        dich("JSONPICKER_CHAPTER_PREFIX", "Chương"),
                        muc.cac_chuong.join(", "),
                        muc.mo_ta_ngan,
                        muc.duong_dan
                    )
                };
                list.set_item_tooltip(ui_idx, &tip);
                self.chi_so_dang_hien.push(real_idx);
            }

            if !self.chi_so_dang_hien.is_empty() {
                list.select(0);
            }
        }

        if let Some(lbl) = self.dem_muc_lbl.as_mut() {
            lbl.set_text(&format!(
                "{} / {} {}",
                self.chi_so_dang_hien.len(),
                self.tat_ca_muc.len(),
                dich("JSONPICKER_UNIT_ITEMS", "mục")
            ));
        }

        self.cap_nhat_thong_tin_dang_chon();
    }

    fn lay_muc_dang_chon(&mut self) -> Option<MucJson> {
        let real_idx = {
            let list = self.danh_sach_list.as_mut()?;
            let sel = list.get_selected_items();
            let ui_idx = sel.get(0)?;
            list.get_item_metadata(ui_idx).try_to::<i32>().ok()? as usize
        };
        self.tat_ca_muc.get(real_idx).cloned()
    }

    fn cap_nhat_thong_tin_dang_chon(&mut self) {
        let thong_tin = self.lay_muc_dang_chon().map(|m| {
            if m.cac_chuong.is_empty() {
                format!("📄 {}  —  {}", m.ten_hien_thi, m.duong_dan)
            } else {
                format!(
                    "📄 {}  |  📚 {}  —  {}",
                    m.ten_hien_thi,
                    m.cac_chuong.join(", "),
                    m.duong_dan
                )
            }
        });
        let co_chon = thong_tin.is_some();

        if let Some(lbl) = self.thong_tin_chon_lbl.as_mut() {
            if let Some(text) = thong_tin {
                lbl.set_text(&text);
            } else {
                lbl.set_text(&dich(
                    "JSONPICKER_EMPTY_HINT",
                    "Không tìm thấy mục phù hợp. Bạn có thể bấm 'Duyệt tệp khác...' để mở từ thư mục ngoài.",
                ));
            }
        }
        if let Some(btn) = self.nut_mo.as_mut() {
            btn.set_disabled(!co_chon);
        }
    }

    fn xac_nhan_mo(&mut self) {
        let Some(duong_dan) = self.lay_muc_dang_chon().map(|m| m.duong_dan.clone()) else {
            return;
        };
        let muc_dich = self.muc_dich_hien_tai.clone();
        self.base_mut().set_visible(false);
        self.base_mut().emit_signal(
            "da_chon_file",
            &[
                GString::from(&duong_dan).to_variant(),
                GString::from(&muc_dich).to_variant(),
            ],
        );
    }

    #[func]
    fn _khi_doi_tu_khoa(&mut self, _text: GString) {
        self.loc_va_hien_thi();
    }

    #[func]
    fn _khi_nhan_enter_tim_kiem(&mut self, _text: GString) {
        self.xac_nhan_mo();
    }

    #[func]
    fn _khi_doi_loc_chuong(&mut self, _idx: i64) {
        self.loc_va_hien_thi();
    }

    #[func]
    fn _khi_chon_dong(&mut self, _idx: i64) {
        self.cap_nhat_thong_tin_dang_chon();
    }

    #[func]
    fn _khi_kich_dup_dong(&mut self, _idx: i64) {
        self.xac_nhan_mo();
    }

    #[func]
    fn _khi_bam_mo(&mut self) {
        self.xac_nhan_mo();
    }

    #[func]
    fn _khi_bam_duyet_tep(&mut self) {
        let muc_dich = self.muc_dich_hien_tai.clone();
        self.base_mut().set_visible(false);
        self.base_mut().emit_signal(
            "yeu_cau_duyet_tep",
            &[GString::from(&muc_dich).to_variant()],
        );
    }

    #[func]
    fn _khi_click_nen_mo(&mut self, event: Gd<InputEvent>) {
        if let Ok(mb) = event.try_cast::<InputEventMouseButton>() {
            if mb.is_pressed() && mb.get_button_index() == MouseButton::LEFT {
                self.dong();
            }
        }
    }
}

#[godot_api]
impl IControl for HopThoaiChonJson {
    fn init(base: Base<Control>) -> Self {
        Self {
            base,
            loai_hien_tai: String::new(),
            muc_dich_hien_tai: String::new(),
            da_xay_ui: false,
            tat_ca_muc: Vec::new(),
            chi_so_dang_hien: Vec::new(),
            cac_ten_chuong_loc: Vec::new(),
            tieu_de_lbl: None,
            dem_muc_lbl: None,
            tim_kiem_input: None,
            loc_chuong_opt: None,
            danh_sach_list: None,
            thong_tin_chon_lbl: None,
            nut_mo: None,
            nut_duyet_tep: None,
            nut_lam_moi: None,
            nut_huy: None,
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

        match key_event.get_keycode() {
            Key::ESCAPE => {
                self.dong();
                if let Some(mut vp) = self.base().get_viewport() {
                    vp.set_input_as_handled();
                }
            }
            Key::ENTER | Key::KP_ENTER => {
                self.xac_nhan_mo();
                if let Some(mut vp) = self.base().get_viewport() {
                    vp.set_input_as_handled();
                }
            }
            Key::DOWN | Key::UP => {
                let buoc = if key_event.get_keycode() == Key::DOWN { 1 } else { -1 };
                let tong = self.chi_so_dang_hien.len() as i32;
                if tong > 0 {
                    if let Some(list) = self.danh_sach_list.as_mut() {
                        let cur = list.get_selected_items().get(0).unwrap_or(-1);
                        let next = (cur + buoc).clamp(0, tong - 1);
                        list.select(next);
                        list.ensure_current_is_visible();
                    }
                    self.cap_nhat_thong_tin_dang_chon();
                    if let Some(mut vp) = self.base().get_viewport() {
                        vp.set_input_as_handled();
                    }
                }
            }
            _ => {}
        }
    }
}

/// Tạo (hoặc lấy lại nếu đã có) `HopThoaiChonJson` gắn vào scene tạo bài hiện tại
pub fn lay_hoac_tao_hop_thoai_chon_json(
    parent: &mut Control,
    chu_so_huu: &Gd<Control>,
    ham_chon: &str,
    ham_duyet_tep: &str,
) -> Gd<HopThoaiChonJson> {
    if let Some(existing) = parent.try_get_node_as::<HopThoaiChonJson>("HopThoaiChonJson") {
        return existing;
    }
    let mut dialog = HopThoaiChonJson::new_alloc();
    dialog.set_name("HopThoaiChonJson");
    dialog.set_visible(false);
    dialog.connect(
        "da_chon_file",
        &Callable::from_object_method(chu_so_huu, ham_chon),
    );
    dialog.connect(
        "yeu_cau_duyet_tep",
        &Callable::from_object_method(chu_so_huu, ham_duyet_tep),
    );
    parent.add_child(&dialog);
    dialog
}

/// Kiểm tra nhanh `HopThoaiChonJson` có đang mở trên scene không (để chặn phím tắt nền)
pub fn dang_mo_hop_thoai_chon_json(parent: &Control) -> bool {
    parent
        .try_get_node_as::<HopThoaiChonJson>("HopThoaiChonJson")
        .map(|d| d.is_visible())
        .unwrap_or(false)
}

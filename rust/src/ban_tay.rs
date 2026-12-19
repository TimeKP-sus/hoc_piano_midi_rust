use std::collections::HashMap;

use godot::builtin::{ Callable, Color, GString, NodePath, Variant, Vector2 };
use godot::classes::tween::{ EaseType, TransitionType };
use godot::classes::{ Control, IControl, Label, Object, TextureRect, Tween };
use godot::obj::{ Base, Gd, WithBaseField };
use godot::prelude::{ GodotClass, godot_api };

use crate::ban_phim_midi::BanPhimMidi;
use crate::khuong_nhac::KhuongNhac;

const THOI_GIAN_LUOT: f64 = 0.10;
const THOI_GIAN_XUAT_HIEN: f64 = 0.11;
const THOI_GIAN_AN: f64 = 0.15;
const THOI_GIAN_NHAC_LEN: f64 = 0.05;
const THOI_GIAN_CHAM_LAI: f64 = 0.06;
const MAU_PANEL_NGON_NGHI: Color = Color::from_rgba(0.32, 0.38, 0.48, 0.22);
const MAU_PANEL_NGON_SANG: Color = Color::from_rgba(1.40, 1.40, 1.40, 1.0);

#[derive(GodotClass)]
#[class(init, base = Control)]
pub struct BanTay {
    #[base]
    base: Base<Control>,

    /// 5 ngón tay trái (`T1`–`T5` -> `t1.png`–`t5.png`) điều khiển bởi Khuông 2 (`K2`).
    ngon_trai: [Option<Gd<TextureRect>>; 5],
    /// 5 ngón tay phải (`P1`–`P5` -> `p1.png`–`p5.png`) điều khiển bởi Khuông 1 (`K1`).
    ngon_phai: [Option<Gd<TextureRect>>; 5],

    /// 5 ngón phát sáng trên Panel bàn tay phía trên (`PanelBanTayTren`).
    panel_ngon_trai: [Option<Gd<TextureRect>>; 5],
    panel_ngon_phai: [Option<Gd<TextureRect>>; 5],
    panel_nhan_trai: [Option<Gd<Label>>; 5],
    panel_nhan_phai: [Option<Gd<Label>>; 5],
    trang_thai_panel_trai: [bool; 5],
    trang_thai_panel_phai: [bool; 5],

    tween_trai: [Option<Gd<Tween>>; 5],
    tween_phai: [Option<Gd<Tween>>; 5],

    /// Phím hiện tại mà từng ngón đang đặt lên (phục vụ nhận diện nốt lặp và giữ vị trí khi resize).
    phim_hien_tai_trai: [Option<i32>; 5],
    phim_hien_tai_phai: [Option<i32>; 5],

    /// Tọa độ đầu ngón tay (fingertip pivot) tương đối bên trong mỗi `TextureRect` sau khi scale.
    dau_ngon_trai: [Vector2; 5],
    dau_ngon_phai: [Vector2; 5],

    /// Lưu các yêu cầu đang hoạt động theo `id_not` cho K1 (Tay phải) và K2 (Tay trái).
    not_hoat_dong_k1: HashMap<i32, Vec<usize>>,
    not_hoat_dong_k2: HashMap<i32, Vec<usize>>,

    midi_node: Option<Gd<BanPhimMidi>>,

    #[export]
    pub cho_phep_ban_tay: bool,
}

#[godot_api]
impl BanTay {
    fn phan_tich_ngon(mau_not: &str) -> Option<usize> {
        match mau_not.trim() {
            "1" => Some(0),
            "2" => Some(1),
            "3" => Some(2),
            "4" => Some(3),
            "5" => Some(4),
            _ => None,
        }
    }

    /// Phân tích mã ngón hỗ trợ cả `"p1"`–`"p5"` (Tay phải), `"t1"`–`"t5"` (Tay trái),
    /// và dạng ngắn `"1"`–`"5"` (tự suy luận Tay phải nếu `id_not >= 36`, Tay trái nếu `id_not < 36`).
    pub fn phan_tich_ma_ngon(token: &str, id_not: i32) -> Option<(bool, usize)> {
        let s: String = token.trim().to_ascii_lowercase();
        if s.is_empty() {
            return None;
        }
        if let Some(rest) = s.strip_prefix('p') {
            return Self::phan_tich_ngon(rest).map(|idx| (true, idx));
        }
        if let Some(rest) = s.strip_prefix('t') {
            return Self::phan_tich_ngon(rest).map(|idx| (false, idx));
        }
        Self::phan_tich_ngon(&s).map(|idx| (id_not >= 36, idx))
    }

    /// Lấy màu 5 ngón chuẩn từ mã ngón (`"1"`..`"5"`, `"p1"`..`"p5"`, `"t1"`..`"t5"`).
    pub fn lay_mau_ngon_tu_ma(token: &str) -> Option<Color> {
        let s = token.trim().to_ascii_lowercase();
        let chu_so = s
            .strip_prefix('p')
            .or_else(|| s.strip_prefix('t'))
            .unwrap_or(&s);
        match chu_so {
            "1" => Some(Color::from_rgba(0.76, 0.28, 0.20, 0.92)),
            "2" => Some(Color::from_rgba(0.14, 0.68, 0.36, 0.92)),
            "3" => Some(Color::from_rgba(0.18, 0.52, 0.90, 0.92)),
            "4" => Some(Color::from_rgba(0.96, 0.78, 0.14, 0.92)),
            "5" => Some(Color::from_rgba(0.58, 0.28, 0.86, 0.92)),
            _ => None,
        }
    }

    fn dat_trang_thai_ngon_panel(&mut self, la_tay_phai: bool, idx: usize, sang: bool) {
        let node_opt = if la_tay_phai {
            self.panel_ngon_phai[idx].clone()
        } else {
            self.panel_ngon_trai[idx].clone()
        };

        if let Some(mut tex) = node_opt {
            let size: Vector2 = tex.get_size();
            tex.set_pivot_offset(size * 0.5);
            if sang {
                tex.set_self_modulate(MAU_PANEL_NGON_SANG);
                tex.set_scale(Vector2::new(1.12, 1.12));
                let obj: Gd<Object> = tex.upcast::<Object>();
                if let Some(mut tween) = self.base_mut().create_tween() {
                    tween.tween_property(
                        &obj,
                        &NodePath::from("scale"),
                        &Variant::from(Vector2::new(1.04, 1.04)),
                        0.14,
                    );
                }
            } else {
                tex.set_self_modulate(MAU_PANEL_NGON_NGHI);
                tex.set_scale(Vector2::new(1.0, 1.0));
            }
        }

        let lbl_opt = if la_tay_phai {
            self.panel_nhan_phai[idx].clone()
        } else {
            self.panel_nhan_trai[idx].clone()
        };
        if let Some(mut lbl) = lbl_opt {
            if sang {
                lbl.set_modulate(Color::from_rgba(1.0, 0.98, 0.85, 1.0));
            } else {
                lbl.set_modulate(Color::from_rgba(0.92, 0.95, 1.0, 0.82));
            }
        }
    }

    fn cap_nhat_panel_ban_tay(&mut self, la_tay_phai: bool) {
        let mut can_sang = [false; 5];
        if self.cho_phep_ban_tay {
            let ban_do: &HashMap<i32, Vec<usize>> = if la_tay_phai {
                &self.not_hoat_dong_k1
            } else {
                &self.not_hoat_dong_k2
            };
            for danh_sach in ban_do.values() {
                for &idx in danh_sach {
                    if idx < 5 {
                        can_sang[idx] = true;
                    }
                }
            }
        }

        for idx in 0..5 {
            let dang_sang = if la_tay_phai {
                self.trang_thai_panel_phai[idx]
            } else {
                self.trang_thai_panel_trai[idx]
            };
            if dang_sang == can_sang[idx] {
                continue;
            }
            if la_tay_phai {
                self.trang_thai_panel_phai[idx] = can_sang[idx];
            } else {
                self.trang_thai_panel_trai[idx] = can_sang[idx];
            }
            self.dat_trang_thai_ngon_panel(la_tay_phai, idx, can_sang[idx]);
        }
    }

    /// Hiển thị trực tiếp 1 ngón tay lên phím `id_not` (dùng cho `HocTimNot`).
    pub fn hien_thi_ngon_cho_phim(&mut self, la_tay_phai: bool, ngon_idx: usize, id_not: i32) {
        if id_not == 100 || ngon_idx >= 5 || !self.cho_phep_ban_tay {
            return;
        }
        if la_tay_phai {
            let ds = self.not_hoat_dong_k1.entry(id_not).or_default();
            if !ds.contains(&ngon_idx) {
                ds.push(ngon_idx);
            }
        } else {
            let ds = self.not_hoat_dong_k2.entry(id_not).or_default();
            if !ds.contains(&ngon_idx) {
                ds.push(ngon_idx);
            }
        }
        self.di_chuyen_ngon_den_phim(la_tay_phai, ngon_idx, id_not);
        self.cap_nhat_panel_ban_tay(la_tay_phai);
    }

    /// Ẩn ngón tay đang đặt trên phím `id_not` (dùng cho `HocTimNot` khi bấm đúng phím).
    pub fn an_ngon_theo_phim(&mut self, id_not: i32) {
        if id_not == 100 || !self.cho_phep_ban_tay {
            return;
        }
        if let Some(ds) = self.not_hoat_dong_k1.remove(&id_not) {
            for ngon_idx in ds {
                self.cap_nhat_ngon_sau_khi_go(true, ngon_idx);
            }
            self.cap_nhat_panel_ban_tay(true);
        }
        if let Some(ds) = self.not_hoat_dong_k2.remove(&id_not) {
            for ngon_idx in ds {
                self.cap_nhat_ngon_sau_khi_go(false, ngon_idx);
            }
            self.cap_nhat_panel_ban_tay(false);
        }
    }

    fn huy_tween(slot: &mut Option<Gd<Tween>>) {
        if let Some(mut tw) = slot.take() {
            if tw.is_valid() {
                tw.kill();
            }
        }
    }

    /// Đo kích thước phím trắng thực tế trên `BanPhimMidi` và scale toàn bộ 10 ảnh ngón tay theo tỷ lệ.
    #[func]
    pub fn cap_nhat_ty_le_ngon(&mut self) {
        let kich_thuoc_phim = self
            .midi_node
            .as_ref()
            .filter(|m| m.is_instance_valid())
            .and_then(|m| m.bind().lay_kich_thuoc_phim_trang())
            .unwrap_or(Vector2::new(30.0, 108.0));

        let rong_ngon_chuan: f32 = (kich_thuoc_phim.x * 0.95).clamp(18.0, 56.0);
        let cao_toi_da: f32 = (kich_thuoc_phim.y * 1.02).clamp(48.0, 180.0);
        let co_chu: i32 = ((rong_ngon_chuan * 0.52).round() as i32).clamp(11, 22);

        for la_tay_phai in [false, true] {
            for idx in 0..5 {
                let node_opt = if la_tay_phai {
                    self.ngon_phai[idx].clone()
                } else {
                    self.ngon_trai[idx].clone()
                };

                let Some(mut tex_node) = node_opt else {
                    continue;
                };

                let tex_size = tex_node
                    .get_texture()
                    .map(|t| t.get_size())
                    .unwrap_or(Vector2::new(62.0, 200.0));
                let ty_le_cao_rong = if tex_size.x > 0.0 {
                    tex_size.y / tex_size.x
                } else {
                    3.0
                };

                // Ngón cái (t1/p1) đặt chéo nên chiều ngang ảnh rộng hơn 1.45x để độ dày thân ngón cân xứng
                let mut w = if idx == 0 {
                    rong_ngon_chuan * 1.45
                } else {
                    rong_ngon_chuan
                };
                let mut h = w * ty_le_cao_rong;

                // Giới hạn chiều cao để ngón tay luôn gọn trong vùng phím, không tràn lên khuông nhạc
                if h > cao_toi_da {
                    let he_so = cao_toi_da / h;
                    h = cao_toi_da;
                    w *= he_so;
                }

                let size_moi = Vector2::new(w, h);
                tex_node.set_size(size_moi);

                // Điểm đầu ngón tay (fingertip) để đặt chính xác lên tâm phím đích
                let dau_ngon: Vector2 = if idx == 0 {
                    if la_tay_phai {
                        Vector2::new(w * 0.24, h * 0.22) // p1: đầu ngón cái ở góc trên-trái
                    } else {
                        Vector2::new(w * 0.76, h * 0.22) // t1: đầu ngón cái ở góc trên-phải
                    }
                } else {
                    Vector2::new(w * 0.50, h * 0.14) // ngón 2..5: đầu ngón ở giữa phía trên
                };

                if la_tay_phai {
                    self.dau_ngon_phai[idx] = dau_ngon;
                } else {
                    self.dau_ngon_trai[idx] = dau_ngon;
                }

                if let Some(mut lbl) = tex_node.try_get_node_as::<Label>("So") {
                    if let Some(ls) = lbl.get_label_settings() {
                        if let Some(mut ls_dup) = ls.duplicate().and_then(|r| r.try_cast::<godot::classes::LabelSettings>().ok()) {
                            ls_dup.set_font_size(co_chu);
                            lbl.set_label_settings(&ls_dup);
                        }
                    }
                }
            }
        }

        // Căn lại ngay vị trí các ngón đang hiển thị nếu vừa đổi độ phân giải
        for idx in 0..5 {
            if let Some(id_not) = self.phim_hien_tai_trai[idx] {
                if let Some(pos) = self.tinh_vi_tri_dich_cuc_bo(false, idx, id_not) {
                    if let Some(tex) = self.ngon_trai[idx].as_mut() {
                        tex.set_position(pos);
                    }
                }
            }
            if let Some(id_not) = self.phim_hien_tai_phai[idx] {
                if let Some(pos) = self.tinh_vi_tri_dich_cuc_bo(true, idx, id_not) {
                    if let Some(tex) = self.ngon_phai[idx].as_mut() {
                        tex.set_position(pos);
                    }
                }
            }
        }
    }

    fn tay_doi_dien_dang_tro_cung_phim(&self, la_tay_phai: bool, id_not: i32) -> bool {
        let ban_do_doi = if la_tay_phai {
            &self.not_hoat_dong_k2
        } else {
            &self.not_hoat_dong_k1
        };
        ban_do_doi.get(&id_not).map(|v| !v.is_empty()).unwrap_or(false)
    }

    fn tinh_vi_tri_dich_cuc_bo(&self, la_tay_phai: bool, ngon_idx: usize, id_not: i32) -> Option<Vector2> {
        let midi = self.midi_node.as_ref()?;
        if !midi.is_instance_valid() {
            return None;
        }
        let (global_anchor, _la_den) = midi.bind().lay_vi_tri_phim(id_not)?;
        let local_anchor = global_anchor - self.base().get_global_position();

        // Nếu cả 2 tay cùng chạm đúng 1 phím -> lệch nhẹ -4px (Trái) / +4px (Phải) để thấy rõ cả 2 ngón
        let lech_x = if self.tay_doi_dien_dang_tro_cung_phim(la_tay_phai, id_not) {
            if la_tay_phai { 4.0 } else { -4.0 }
        } else {
            0.0
        };

        let dau_ngon = if la_tay_phai {
            self.dau_ngon_phai[ngon_idx]
        } else {
            self.dau_ngon_trai[ngon_idx]
        };

        let node_size = if la_tay_phai {
            self.ngon_phai[ngon_idx].as_ref().map(|n| n.get_size())
        } else {
            self.ngon_trai[ngon_idx].as_ref().map(|n| n.get_size())
        }
        .unwrap_or(Vector2::new(30.0, 90.0));

        let mut pos = Vector2::new(
            local_anchor.x + lech_x - dau_ngon.x,
            local_anchor.y - dau_ngon.y,
        );

        let chieu_rong_khung = self.base().get_size().x;
        if chieu_rong_khung > node_size.x + 4.0 {
            pos.x = pos.x.clamp(2.0, chieu_rong_khung - node_size.x - 2.0);
        }

        Some(pos)
    }

    fn di_chuyen_ngon_den_phim(&mut self, la_tay_phai: bool, ngon_idx: usize, id_not: i32) {
        let Some(vi_tri_dich) = self.tinh_vi_tri_dich_cuc_bo(la_tay_phai, ngon_idx, id_not) else {
            return;
        };

        if la_tay_phai {
            Self::huy_tween(&mut self.tween_phai[ngon_idx]);
        } else {
            Self::huy_tween(&mut self.tween_trai[ngon_idx]);
        }

        let node_opt = if la_tay_phai {
            self.ngon_phai[ngon_idx].clone()
        } else {
            self.ngon_trai[ngon_idx].clone()
        };
        let Some(mut tex_node) = node_opt else {
            return;
        };

        let phim_cu = if la_tay_phai {
            self.phim_hien_tai_phai[ngon_idx]
        } else {
            self.phim_hien_tai_trai[ngon_idx]
        };
        if la_tay_phai {
            self.phim_hien_tai_phai[ngon_idx] = Some(id_not);
        } else {
            self.phim_hien_tai_trai[ngon_idx] = Some(id_not);
        }

        let dang_an = tex_node.get_modulate().a <= 0.05;
        let obj: Gd<Object> = tex_node.clone().upcast::<Object>();

        let Some(mut tween) = self.base_mut().create_tween() else {
            tex_node.set_position(vi_tri_dich);
            tex_node.set_modulate(Color::from_rgba(1.0, 1.0, 1.0, 1.0));
            return;
        };

        if dang_an {
            // Xuất hiện lần đầu: đặt sẵn gần đích (y + 14) rồi lướt nhẹ lên vị trí phím & hiện dần (không bay từ (0,0))
            tex_node.set_position(Vector2::new(vi_tri_dich.x, vi_tri_dich.y + 14.0));
            tween.set_parallel_ex().parallel(true).done();
            if let Some(mut pt) = tween.tween_property(
                &obj,
                &NodePath::from("position"),
                &Variant::from(vi_tri_dich),
                THOI_GIAN_XUAT_HIEN,
            ) {
                pt.set_trans(TransitionType::CUBIC);
                pt.set_ease(EaseType::OUT);
            }
            if let Some(mut mt) = tween.tween_property(
                &obj,
                &NodePath::from("modulate:a"),
                &Variant::from(1.0_f32),
                THOI_GIAN_XUAT_HIEN,
            ) {
                mt.set_trans(TransitionType::CUBIC);
                mt.set_ease(EaseType::OUT);
            }
        } else if phim_cu == Some(id_not) {
            // Nốt lặp cùng 1 ngón trên cùng 1 phím: nhấc nhẹ -5px rồi gõ xuống lại
            tex_node.set_modulate(Color::from_rgba(1.0, 1.0, 1.0, 1.0));
            let diem_nhac = Vector2::new(vi_tri_dich.x, vi_tri_dich.y - 5.0);
            if let Some(mut p1) = tween.tween_property(
                &obj,
                &NodePath::from("position"),
                &Variant::from(diem_nhac),
                THOI_GIAN_NHAC_LEN,
            ) {
                p1.set_trans(TransitionType::CUBIC);
                p1.set_ease(EaseType::OUT);
            }
            if let Some(mut p2) = tween.tween_property(
                &obj,
                &NodePath::from("position"),
                &Variant::from(vi_tri_dich),
                THOI_GIAN_CHAM_LAI,
            ) {
                p2.set_trans(TransitionType::CUBIC);
                p2.set_ease(EaseType::IN_OUT);
            }
        } else {
            // Đang hiển thị -> lướt mượt sang phím mới
            tween.set_parallel_ex().parallel(true).done();
            if let Some(mut pt) = tween.tween_property(
                &obj,
                &NodePath::from("position"),
                &Variant::from(vi_tri_dich),
                THOI_GIAN_LUOT,
            ) {
                pt.set_trans(TransitionType::CUBIC);
                pt.set_ease(EaseType::OUT);
            }
            if let Some(mut mt) = tween.tween_property(
                &obj,
                &NodePath::from("modulate:a"),
                &Variant::from(1.0_f32),
                THOI_GIAN_LUOT,
            ) {
                mt.set_trans(TransitionType::CUBIC);
                mt.set_ease(EaseType::OUT);
            }
        }

        if la_tay_phai {
            self.tween_phai[ngon_idx] = Some(tween);
        } else {
            self.tween_trai[ngon_idx] = Some(tween);
        }
    }

    fn tim_phim_con_lai_cho_ngon(&self, la_tay_phai: bool, ngon_idx: usize) -> Option<i32> {
        let ban_do = if la_tay_phai {
            &self.not_hoat_dong_k1
        } else {
            &self.not_hoat_dong_k2
        };
        for (&id_not, ds_ngon) in ban_do {
            if ds_ngon.contains(&ngon_idx) {
                return Some(id_not);
            }
        }
        None
    }

    fn lam_mo_ngon(&mut self, la_tay_phai: bool, ngon_idx: usize) {
        if la_tay_phai {
            Self::huy_tween(&mut self.tween_phai[ngon_idx]);
            self.phim_hien_tai_phai[ngon_idx] = None;
        } else {
            Self::huy_tween(&mut self.tween_trai[ngon_idx]);
            self.phim_hien_tai_trai[ngon_idx] = None;
        }

        let node_opt = if la_tay_phai {
            self.ngon_phai[ngon_idx].clone()
        } else {
            self.ngon_trai[ngon_idx].clone()
        };
        let Some(mut tex_node) = node_opt else {
            return;
        };

        if tex_node.get_modulate().a <= 0.01 {
            tex_node.set_modulate(Color::from_rgba(1.0, 1.0, 1.0, 0.0));
            return;
        }

        let obj: Gd<Object> = tex_node.upcast::<Object>();
        let tween_opt = self.base_mut().create_tween();
        if let Some(mut tween) = tween_opt {
            if let Some(mut mt) = tween.tween_property(
                &obj,
                &NodePath::from("modulate:a"),
                &Variant::from(0.0_f32),
                THOI_GIAN_AN,
            ) {
                mt.set_trans(TransitionType::CUBIC);
                mt.set_ease(EaseType::OUT);
            }
            if la_tay_phai {
                self.tween_phai[ngon_idx] = Some(tween);
            } else {
                self.tween_trai[ngon_idx] = Some(tween);
            }
        }
    }

    fn cap_nhat_ngon_sau_khi_go(&mut self, la_tay_phai: bool, ngon_idx: usize) {
        if let Some(phim_khac) = self.tim_phim_con_lai_cho_ngon(la_tay_phai, ngon_idx) {
            self.di_chuyen_ngon_den_phim(la_tay_phai, ngon_idx, phim_khac);
        } else {
            self.lam_mo_ngon(la_tay_phai, ngon_idx);
        }
        self.cap_nhat_panel_ban_tay(la_tay_phai);
    }

    /// Khuông 1 (`K1`) -> Tay phải (`P1`–`P5`)
    #[func]
    pub fn xu_ly_not_vao_k1(&mut self, id_not: i32, mau_not: GString) {
        if id_not == 100 || !self.cho_phep_ban_tay {
            return;
        }
        if let Some(ngon_idx) = Self::phan_tich_ngon(&mau_not.to_string()) {
            self.not_hoat_dong_k1
                .entry(id_not)
                .or_default()
                .push(ngon_idx);
            self.di_chuyen_ngon_den_phim(true, ngon_idx, id_not);
            self.cap_nhat_panel_ban_tay(true);
        }
    }

    /// Khuông 2 (`K2`) -> Tay trái (`T1`–`T5`)
    #[func]
    pub fn xu_ly_not_vao_k2(&mut self, id_not: i32, mau_not: GString) {
        if id_not == 100 || !self.cho_phep_ban_tay {
            return;
        }
        if let Some(ngon_idx) = Self::phan_tich_ngon(&mau_not.to_string()) {
            self.not_hoat_dong_k2
                .entry(id_not)
                .or_default()
                .push(ngon_idx);
            self.di_chuyen_ngon_den_phim(false, ngon_idx, id_not);
            self.cap_nhat_panel_ban_tay(false);
        }
    }

    #[func]
    pub fn xu_ly_not_ra_k1(&mut self, id_not: i32) {
        if id_not == 100 || !self.cho_phep_ban_tay {
            return;
        }
        let ngon_da_go = if let Some(ds) = self.not_hoat_dong_k1.get_mut(&id_not) {
            let removed = if !ds.is_empty() { Some(ds.remove(0)) } else { None };
            if ds.is_empty() {
                self.not_hoat_dong_k1.remove(&id_not);
            }
            removed
        } else {
            None
        };

        if let Some(ngon_idx) = ngon_da_go {
            self.cap_nhat_ngon_sau_khi_go(true, ngon_idx);
        }
    }

    #[func]
    pub fn xu_ly_not_ra_k2(&mut self, id_not: i32) {
        if id_not == 100 || !self.cho_phep_ban_tay {
            return;
        }
        let ngon_da_go = if let Some(ds) = self.not_hoat_dong_k2.get_mut(&id_not) {
            let removed = if !ds.is_empty() { Some(ds.remove(0)) } else { None };
            if ds.is_empty() {
                self.not_hoat_dong_k2.remove(&id_not);
            }
            removed
        } else {
            None
        };

        if let Some(ngon_idx) = ngon_da_go {
            self.cap_nhat_ngon_sau_khi_go(false, ngon_idx);
        }
    }

    #[func]
    pub fn xu_ly_phim_duoc_bam(&mut self, so_phim: i32) {
        if so_phim == 100 || !self.cho_phep_ban_tay {
            return;
        }

        if let Some(ds) = self.not_hoat_dong_k1.get_mut(&so_phim) {
            let removed = if !ds.is_empty() { Some(ds.remove(0)) } else { None };
            if ds.is_empty() {
                self.not_hoat_dong_k1.remove(&so_phim);
            }
            if let Some(ngon_idx) = removed {
                self.cap_nhat_ngon_sau_khi_go(true, ngon_idx);
                return;
            }
        }

        if let Some(ds) = self.not_hoat_dong_k2.get_mut(&so_phim) {
            let removed = if !ds.is_empty() { Some(ds.remove(0)) } else { None };
            if ds.is_empty() {
                self.not_hoat_dong_k2.remove(&so_phim);
            }
            if let Some(ngon_idx) = removed {
                self.cap_nhat_ngon_sau_khi_go(false, ngon_idx);
            }
        }
    }

    /// Công tắc tổng bật/tắt hoàn toàn `BanTay`:
    /// - Khi `false`: hủy mọi Tween, ẩn cả 10 ngón (`modulate.a = 0`, `visible = false`) và ẩn chính `BanTay`.
    /// - Khi `true`: hiện `BanTay` và cho phép nhận tín hiệu di chuyển ngón bình thường.
    #[func]
    pub fn bat_tat_ban_tay(&mut self, bat: bool) {
        self.cho_phep_ban_tay = bat;
        if !bat {
            self.xoa_tat_ca_goi_y();
            for idx in 0..5 {
                if let Some(tex) = self.ngon_trai[idx].as_mut() {
                    tex.set_visible(false);
                }
                if let Some(tex) = self.ngon_phai[idx].as_mut() {
                    tex.set_visible(false);
                }
            }
            self.base_mut().set_visible(false);
        } else {
            self.base_mut().set_visible(true);
            for idx in 0..5 {
                if let Some(tex) = self.ngon_trai[idx].as_mut() {
                    tex.set_visible(true);
                }
                if let Some(tex) = self.ngon_phai[idx].as_mut() {
                    tex.set_visible(true);
                }
            }
            self.cap_nhat_ty_le_ngon();
        }
    }

    #[func]
    pub fn dat_cho_phep_hien_thi(&mut self, bat: bool) {
        self.bat_tat_ban_tay(bat);
    }

    #[func]
    pub fn xoa_tat_ca_goi_y(&mut self) {
        self.not_hoat_dong_k1.clear();
        self.not_hoat_dong_k2.clear();
        for idx in 0..5 {
            Self::huy_tween(&mut self.tween_trai[idx]);
            Self::huy_tween(&mut self.tween_phai[idx]);
            self.phim_hien_tai_trai[idx] = None;
            self.phim_hien_tai_phai[idx] = None;
            if let Some(tex) = self.ngon_trai[idx].as_mut() {
                tex.set_modulate(Color::from_rgba(1.0, 1.0, 1.0, 0.0));
            }
            if let Some(tex) = self.ngon_phai[idx].as_mut() {
                tex.set_modulate(Color::from_rgba(1.0, 1.0, 1.0, 0.0));
            }
            self.trang_thai_panel_trai[idx] = false;
            self.trang_thai_panel_phai[idx] = false;
            self.dat_trang_thai_ngon_panel(false, idx, false);
            self.dat_trang_thai_ngon_panel(true, idx, false);
        }
    }

    fn ket_noi_tin_hieu_tu_dong(&mut self) {
        let cb_vao_k1: Callable = self.base().callable("xu_ly_not_vao_k1");
        let cb_ra_k1: Callable = self.base().callable("xu_ly_not_ra_k1");
        let cb_vao_k2: Callable = self.base().callable("xu_ly_not_vao_k2");
        let cb_ra_k2: Callable = self.base().callable("xu_ly_not_ra_k2");
        let cb_bam: Callable = self.base().callable("xu_ly_phim_duoc_bam");

        let mut co_khuong_nhac = false;

        if let Some(mut k1) = self.base().try_get_node_as::<KhuongNhac>("../QuanLySheet/K1") {
            co_khuong_nhac = true;
            if !k1.is_connected("not_vao_area", &cb_vao_k1) {
                k1.connect("not_vao_area", &cb_vao_k1);
            }
            if !k1.is_connected("not_ra_area", &cb_ra_k1) {
                k1.connect("not_ra_area", &cb_ra_k1);
            }
        }

        if let Some(mut k2) = self.base().try_get_node_as::<KhuongNhac>("../QuanLySheet/K2") {
            co_khuong_nhac = true;
            if !k2.is_connected("not_vao_area", &cb_vao_k2) {
                k2.connect("not_vao_area", &cb_vao_k2);
            }
            if !k2.is_connected("not_ra_area", &cb_ra_k2) {
                k2.connect("not_ra_area", &cb_ra_k2);
            }
        }

        self.midi_node = self.base().try_get_node_as::<BanPhimMidi>("../MIDI/BanPhimPiano");
        if co_khuong_nhac {
            if let Some(mut midi) = self.midi_node.clone() {
                if !midi.is_connected("phim_vua_duoc_bam", &cb_bam) {
                    midi.connect("phim_vua_duoc_bam", &cb_bam);
                }
            }
        }

        let cb_resize: Callable = self.base().callable("cap_nhat_ty_le_ngon");
        if let Some(mut vp) = self.base().get_viewport() {
            if !vp.is_connected("size_changed", &cb_resize) {
                vp.connect("size_changed", &cb_resize);
            }
        }
    }
}

#[godot_api]
impl IControl for BanTay {
    fn ready(&mut self) {
        self.cho_phep_ban_tay = true;

        for i in 0..5 {
            self.ngon_trai[i] = self.base().try_get_node_as::<TextureRect>(&format!("T{}", i + 1));
            self.ngon_phai[i] = self.base().try_get_node_as::<TextureRect>(&format!("P{}", i + 1));

            let ten_ngon = format!("Ngon{}", i + 1);
            let dp_trai = format!("PanelBanTayTren/HBox/TayTrai/KhungTay/LopTay/{}", ten_ngon);
            let dp_phai = format!("PanelBanTayTren/HBox/TayPhai/KhungTay/LopTay/{}", ten_ngon);
            self.panel_ngon_trai[i] = self.base().try_get_node_as::<TextureRect>(&dp_trai);
            self.panel_ngon_phai[i] = self.base().try_get_node_as::<TextureRect>(&dp_phai);
            self.panel_nhan_trai[i] = self.base().try_get_node_as::<Label>(&format!("{}/So", dp_trai));
            self.panel_nhan_phai[i] = self.base().try_get_node_as::<Label>(&format!("{}/So", dp_phai));
        }

        self.xoa_tat_ca_goi_y();
        self.ket_noi_tin_hieu_tu_dong();
        self.base_mut().call_deferred("cap_nhat_ty_le_ngon", &[]);
    }

    fn exit_tree(&mut self) {
        self.xoa_tat_ca_goi_y();
    }
}

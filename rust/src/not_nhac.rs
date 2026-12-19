use godot::builtin::{ Color, GString, NodePath, Rect2, Variant, Vector2 };
use godot::classes::tween::{ EaseType, TransitionType };
use godot::classes::{ Area2D, CollisionShape2D, IArea2D, Label, Object, Panel, RectangleShape2D, Tween };
use godot::obj::{ Gd, NewGd, WithBaseField };
use godot::{ obj::Base, prelude::{ godot_api, GodotClass } };

use crate::check_ten_not::co_thang_giang;

#[derive(GodotClass)]
#[class(init, base = Area2D)]
pub struct NotNhac {
    #[base]
    base: Base<Area2D>,
    id_not: i32,
    nhip_dich: f32,
    nhip_giu: f32,
    mau_not: String,
    chuyen_not: i32,
    ten_not: GString,
    ten_khac: GString,
    hien_thi_ten_khac: bool,
    da_duoc_danh: bool,
    dang_giu: bool,
    chieu_dai_duoi: f32,
    la_vach_canh_bao: bool,
    dang_duoc_chon: bool,
    panel_nen: Option<Gd<Panel>>,
    label_ten: Option<Gd<Label>>,
    active_tween: Option<Gd<Tween>>,
    da_luu_goc: bool,
    panel_pos_goc: Vector2,
    panel_size_goc: Vector2,
    label_pos_goc: Vector2,
    label_scale_goc: Vector2,
}

#[godot_api]
impl NotNhac {
    #[allow(dead_code)]
    pub fn get_ten_not(&self) -> GString {
        self.ten_not.clone()
    }
    pub fn set_chieu_dai_duoi(&mut self, chieu_dai: f32) {
        self.chieu_dai_duoi = chieu_dai;
    }
    #[allow(dead_code)]
    pub fn get_chieu_dai_duoi(&self) -> f32 {
        self.chieu_dai_duoi
    }
    #[allow(dead_code)]
    pub fn get_dang_giu(&self) -> bool {
        self.dang_giu
    }
    pub fn set_ten_not(&mut self, ten: GString) {
        self.ten_not = ten;
    }

    pub fn set_ten_khac(&mut self, ten: GString) {
        self.ten_khac = ten;
    }

    pub fn get_ten_khac(&self) -> GString {
        self.ten_khac.clone()
    }

    pub fn set_hien_thi_ten_khac(&mut self, hien_thi: bool) {
        self.hien_thi_ten_khac = hien_thi;
        self.cap_nhat_nhan_ten();
    }

    fn dam_bao_cache_node(&mut self) {
        if self.panel_nen.is_none() && !self.la_vach_canh_bao {
            self.panel_nen = self.base().try_get_node_as::<Panel>("nen");
        }
        if self.label_ten.is_none() {
            self.label_ten = self.base().try_get_node_as::<Label>("Label");
        }
        if !self.da_luu_goc {
            if let Some(panel) = self.panel_nen.as_ref() {
                self.panel_pos_goc = panel.get_position();
                self.panel_size_goc = panel.get_size();
            }
            if let Some(label) = self.label_ten.as_ref() {
                self.label_pos_goc = label.get_position();
                self.label_scale_goc = label.get_scale();
            }
            self.da_luu_goc = true;
        }
    }

    pub fn huy_tween_hien_tai(&mut self) {
        if let Some(mut tween) = self.active_tween.take() {
            if tween.is_valid() {
                tween.kill();
            }
        }
    }

    /// Đặt lại toàn bộ trạng thái hình ảnh & logic của một NotNhac thường lấy từ pool để tái sử dụng.
    #[allow(clippy::too_many_arguments)]
    pub fn tai_su_dung(
        &mut self,
        id_not: i32,
        mau_not: &str,
        nhip_dich: f32,
        nhip_giu: f32,
        chuyen_not: i32,
        ten_not: GString,
        ten_khac: GString,
        hien_thi_ten_khac: bool,
        chieu_dai_duoi: f32,
    ) {
        self.huy_tween_hien_tai();
        self.dam_bao_cache_node();

        self.id_not = id_not;
        self.nhip_dich = nhip_dich;
        self.nhip_giu = nhip_giu;
        self.chuyen_not = chuyen_not;
        self.ten_not = ten_not;
        self.ten_khac = ten_khac;
        self.hien_thi_ten_khac = hien_thi_ten_khac;
        self.chieu_dai_duoi = chieu_dai_duoi;
        self.da_duoc_danh = false;
        self.dang_giu = false;
        self.dang_duoc_chon = false;

        self.base_mut().set_modulate(Color::from_rgba(1.0, 1.0, 1.0, 1.0));
        self.base_mut().set_scale(Vector2::new(1.0, 1.0));

        // Khôi phục hình học mặc định của Panel và Label trước khi áp dụng chiều dài đuôi / phím đen
        if let Some(panel) = self.panel_nen.as_mut() {
            panel.set_position(self.panel_pos_goc);
            let mut size = self.panel_size_goc;
            if chieu_dai_duoi > 0.0 {
                size.x += chieu_dai_duoi;
            }
            panel.set_size(size);
        }
        if let Some(label) = self.label_ten.as_mut() {
            label.set_position(self.label_pos_goc);
            label.set_scale(self.label_scale_goc);
            label.set_modulate(Color::from_rgba(1.0, 1.0, 1.0, 1.0));
        }

        self.set_mau_not(mau_not);
        self.cap_nhat_nhan_ten();
        if co_thang_giang(self.id_not) {
            self.thiet_lap_giao_dien_not_den();
        }
    }

    /// Cập nhật chữ hiển thị trên Label dựa vào chế độ bật/tắt tên khác
    pub fn cap_nhat_nhan_ten(&mut self) {
        if self.la_vach_canh_bao {
            return;
        }
        self.dam_bao_cache_node();
        let text: GString = if self.hien_thi_ten_khac && !self.ten_khac.is_empty() {
            self.ten_khac.clone()
        } else {
            self.ten_not.clone()
        };
        if let Some(label) = self.label_ten.as_mut() {
            label.set_text(&text);
        }
    }

    pub fn set_nhip_dich(&mut self, nhip: f32) {
        self.nhip_dich = nhip;
    }
    pub fn get_nhip_dich(&self) -> f32 {
        self.nhip_dich
    }

    pub fn set_nhip_giu_goc(&mut self, nhip_giu: f32) {
        self.nhip_giu = nhip_giu;
    }
    pub fn get_nhip_giu_goc(&self) -> f32 {
        self.nhip_giu
    }

    pub fn get_mau_not(&self) -> String {
        self.mau_not.clone()
    }

    pub fn set_chuyen_not(&mut self, chuyen: i32) {
        self.chuyen_not = chuyen;
    }
    pub fn get_chuyen_not(&self) -> i32 {
        self.chuyen_not
    }

    /// Hiệu ứng khi được chọn hoặc hủy chọn trong TaoSheet
    pub fn set_duoc_chon(&mut self, chon: bool) {
        self.dang_duoc_chon = chon;
        if self.la_vach_canh_bao {
            if let Some(mut label) = self.base_mut().try_get_node_as::<Label>("Label") {
                if chon {
                    label.set_modulate(Color::from_rgba(1.0, 0.9, 0.1, 1.0));
                    label.set_scale(Vector2::new(1.05, 1.05));
                } else {
                    label.set_modulate(Color::from_rgba(0.6, 0.2, 0.9, 1.0));
                    label.set_scale(Vector2::new(0.8, 0.8));
                }
            }
            self.base_mut().queue_redraw();
        } else if chon {
            self.dam_bao_cache_node();
            self.base_mut().set_modulate(Color::from_rgba(1.0, 1.0, 1.0, 1.0));
            self.base_mut().set_scale(Vector2::new(1.10, 1.10));
            if let Some(panel) = self.panel_nen.as_mut() {
                panel.set_self_modulate(Color::from_rgba(1.0, 0.94, 0.30, 1.0));
            }
            if let Some(label) = self.label_ten.as_mut() {
                label.set_modulate(Color::from_rgba(0.05, 0.08, 0.14, 1.0));
            }
        } else {
            self.dam_bao_cache_node();
            self.base_mut().set_modulate(Color::from_rgba(1.0, 1.0, 1.0, 1.0));
            self.base_mut().set_scale(Vector2::new(1.0, 1.0));
            let mau_hien_tai = self.mau_not.clone();
            self.set_mau_not(&mau_hien_tai);
            if co_thang_giang(self.id_not) {
                if let Some(panel) = self.panel_nen.as_mut() {
                    let mau_cu = panel.get_self_modulate();
                    panel.set_self_modulate(Color::from_rgba(
                        (mau_cu.r * 0.8).max(0.0),
                        (mau_cu.g * 0.8).max(0.0),
                        (mau_cu.b * 0.8).max(0.0),
                        mau_cu.a,
                    ));
                }
            }
            if let Some(label) = self.label_ten.as_mut() {
                label.set_modulate(Color::from_rgba(1.0, 1.0, 1.0, 1.0));
            }
        }
    }

    pub fn bat_dau_giu(&mut self) {
        self.dang_giu = true;
        self.da_duoc_danh = true;
        self.huy_tween_hien_tai();

        self.base_mut().set_modulate(Color::from_rgba(1.38, 1.28, 0.65, 1.0));
        self.base_mut().set_scale(Vector2::new(1.24, 1.24));

        let doi_tuong = self.base().clone().upcast::<Object>();

        let tween_opt = self.base_mut().create_tween();
        if let Some(mut tween) = tween_opt {
            tween.set_trans(TransitionType::CUBIC);
            tween.set_ease(EaseType::OUT);
            tween.tween_property(
                &doi_tuong,
                &NodePath::from("scale"),
                &Variant::from(Vector2::new(1.06, 1.06)),
                0.14
            );
            self.active_tween = Some(tween);
        }
    }

    pub fn ket_thuc_giu(&mut self) {
        self.dang_giu = false;
        self.huy_tween_hien_tai();

        let doi_tuong = self.base().clone().upcast::<Object>();

        let tween_opt = self.base_mut().create_tween();
        if let Some(mut tween) = tween_opt {
            tween.set_parallel();
            tween.set_trans(TransitionType::CUBIC);
            tween.set_ease(EaseType::OUT);
            tween.tween_property(
                &doi_tuong,
                &NodePath::from("modulate"),
                &Variant::from(Color::from_rgba(0.45, 0.98, 1.0, 0.0)),
                0.18
            );
            tween.tween_property(
                &doi_tuong,
                &NodePath::from("scale"),
                &Variant::from(Vector2::new(1.18, 1.18)),
                0.18
            );
            self.active_tween = Some(tween);
        }
    }

    pub fn da_danh_trat(&mut self) {
        self.huy_tween_hien_tai();
        self.base_mut().set_modulate(Color::from_rgba(1.35, 0.18, 0.18, 0.95));

        let doi_tuong = self.base().clone().upcast::<Object>();

        let tween_opt = self.base_mut().create_tween();
        if let Some(mut tween) = tween_opt {
            tween.set_parallel();
            tween.set_trans(TransitionType::CUBIC);
            tween.set_ease(EaseType::OUT);
            tween.tween_property(
                &doi_tuong,
                &NodePath::from("scale"),
                &Variant::from(Vector2::new(0.62, 0.62)),
                0.26
            );
            tween.tween_property(
                &doi_tuong,
                &NodePath::from("modulate"),
                &Variant::from(Color::from_rgba(1.0, 0.08, 0.08, 0.0)),
                0.26
            );
            self.active_tween = Some(tween);
        }
    }

    pub fn set_mau_not(&mut self, mau: &str) {
        self.mau_not = mau.to_string();
        self.dam_bao_cache_node();
        let mau_sac: Color = match mau {
            "1" => Color::from_rgba(0.76, 0.28, 0.20, 1.0),
            "2" => Color::from_rgba(0.14, 0.68, 0.36, 1.0),
            "3" => Color::from_rgba(0.18, 0.52, 0.90, 1.0),
            "4" => Color::from_rgba(0.96, 0.78, 0.14, 1.0),
            "5" => Color::from_rgba(0.58, 0.28, 0.86, 1.0),
            _ => Color::from_rgba(0.48, 0.56, 0.66, 1.0),
        };

        if let Some(panel) = self.panel_nen.as_mut() {
            panel.set_self_modulate(mau_sac);
        }
    }

    #[allow(dead_code)]
    pub fn get_da_duoc_danh(&self) -> bool {
        self.da_duoc_danh
    }

    #[func]
    pub fn da_duoc_danh(&mut self) {
        self.da_duoc_danh = true;
        self.base_mut().set_modulate(Color::from_rgba(0.5, 0.5, 0.5, 1.0));
    }

    pub fn set_id_not(&mut self, id: i32) {
        self.id_not = id;
    }
    pub fn get_id_not(&self) -> i32 {
        self.id_not
    }

    pub fn bien_thanh_vach_canh_bao(&mut self) {
        self.da_duoc_danh = true;
        self.la_vach_canh_bao = true;

        if let Some(mut panel) = self.panel_nen.take().or_else(|| self.base_mut().try_get_node_as::<Panel>("nen")) {
            panel.queue_free();
        }

        if let Some(mut label) = self.base_mut().try_get_node_as::<Label>("Label") {
            label.set_position(Vector2::new(-4.0, -23.0));
            label.set_modulate(Color::from_rgba(0.6, 0.2, 0.9, 1.0));
            label.set_scale(Vector2::new(0.8, 0.8));
        }

        // Mở rộng vùng va chạm dọc theo vạch cảnh báo để dễ click chọn trong TaoSheet
        let children = self.base().get_children();
        for child in children.iter_shared() {
            if let Ok(mut col) = child.try_cast::<CollisionShape2D>() {
                let mut rect_shape = RectangleShape2D::new_gd();
                rect_shape.set_size(Vector2::new(18.0, 245.0));
                col.set_shape(&rect_shape);
                col.set_position(Vector2::new(1.0, 98.0));
                break;
            }
        }

        self.base_mut().queue_redraw();
    }

    pub fn thiet_lap_giao_dien_not_den(&mut self) {
        if !co_thang_giang(self.id_not) || self.la_vach_canh_bao {
            return;
        }

        self.dam_bao_cache_node();

        // 1. Lấy node "nen" (Panel) để thu nhỏ chiều cao và làm đậm màu
        if let Some(panel) = self.panel_nen.as_mut() {
            // Lấy kích thước hiện tại
            let size: Vector2 = panel.get_size();
            
            // Ép dẹp trục Y (Ví dụ từ 14px xuống 10px), giữ nguyên trục X
            let chieu_cao_moi: f32 = size.y * 0.9; 
            panel.set_size(Vector2::new(size.x, chieu_cao_moi));
            
            // Căn giữa chính xác trục Y sau khi thu nhỏ
            let pos: Vector2 = panel.get_position();
            panel.set_position(Vector2::new(pos.x, pos.y + (size.y - chieu_cao_moi) * 0.5));
            
            // Làm đậm màu nền hiện tại lên một chút (giảm độ sáng RGB đi 20%)
            let mau_cu: Color = panel.get_self_modulate();
            let mau_dam_hon: Color = Color::from_rgba(
                (mau_cu.r * 0.8).max(0.0),
                (mau_cu.g * 0.8).max(0.0),
                (mau_cu.b * 0.8).max(0.0),
                mau_cu.a,
            );
            panel.set_self_modulate(mau_dam_hon);
        }

        // 2. Thu nhỏ chữ và căn giữa theo chiều cao mới
        if let Some(label) = self.label_ten.as_mut() {
            label.set_scale(Vector2::new(0.9, 0.9));
            let label_pos: Vector2 = label.get_position();
            label.set_position(Vector2::new(label_pos.x, label_pos.y + 1.0));
        }
    }
}

#[godot_api]
impl IArea2D for NotNhac {
    fn ready(&mut self) {
        self.dam_bao_cache_node();
        let text: GString = if !self.la_vach_canh_bao && self.hien_thi_ten_khac && !self.ten_khac.is_empty() {
            self.ten_khac.clone()
        } else {
            self.ten_not.clone()
        };

        if let Some(label) = self.label_ten.as_mut() {
            label.set_text(&text);
        }
        if co_thang_giang(self.id_not) {
            self.thiet_lap_giao_dien_not_den();
        }
    }

    fn draw(&mut self) {
        if self.la_vach_canh_bao {
            let (do_rong, mau_canh_bao) = if self.dang_duoc_chon {
                (4.0, Color::from_rgba(1.0, 0.85, 0.1, 1.0))
            } else {
                (2.0, Color::from_rgba(0.6, 0.2, 0.9, 0.6))
            };
            let hinh_chu_nhat: Rect2 = Rect2::new(Vector2::new(0.0, -2.0), Vector2::new(do_rong, 220.0));
            self.base_mut().draw_rect(hinh_chu_nhat, mau_canh_bao);
        }
    }
}

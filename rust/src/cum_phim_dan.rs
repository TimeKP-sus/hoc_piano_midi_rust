use godot::{
    builtin::{ Color, GString, Rect2, Vector2 },
    classes::{ Control, IControl, Input, InputEvent, InputEventMouse, Label, TextureRect },
    global::MouseButton,
    obj::{ Base, Gd, WithBaseField },
    register::{ godot_api, GodotClass },
};

use crate::ban_phim_midi::BanPhimMidi;

#[derive(GodotClass)]
#[class(init, base = Control)]
pub struct CumPhimDan {
    #[base]
    base: Base<Control>,
    #[export]
    cum_so: i32,
    ban_phim_midi: Option<Gd<BanPhimMidi>>,
    phim_chuot_dang_bam: i32,
    cac_phim: [Option<Gd<TextureRect>>; 12],
}

#[godot_api]
impl CumPhimDan {
    fn la_phim_den(so_phim_trong_cum: i32) -> bool {
        matches!(so_phim_trong_cum, 2 | 4 | 7 | 9 | 11)
    }

    fn mau_mac_dinh(so_phim_trong_cum: i32) -> Color {
        if Self::la_phim_den(so_phim_trong_cum) {
            Color::from_rgba(0.12, 0.12, 0.14, 1.0) // Màu mặc định phím đen
        } else {
            Color::from_rgba(1.0, 1.0, 1.0, 1.0) // Màu mặc định phím trắng
        }
    }

    fn dat_mau_phim(&mut self, so_phim_trong_cum: i32, mau: Color) {
        if (1..=12).contains(&so_phim_trong_cum) {
            if let Some(phim) = &mut self.cac_phim[(so_phim_trong_cum - 1) as usize] {
                phim.set_modulate(mau);
            }
        }
    }

    /// Trả về hình chữ nhật toàn cục (`Rect2`) của phím (1..=12) và cờ `la_phim_den`.
    pub fn lay_global_rect_phim(&self, so_phim_trong_cum: i32) -> Option<(Rect2, bool)> {
        if !(1..=12).contains(&so_phim_trong_cum) {
            return None;
        }
        let phim = self.cac_phim[(so_phim_trong_cum - 1) as usize].as_ref()?;
        if !phim.is_instance_valid() {
            return None;
        }
        Some((phim.get_global_rect(), Self::la_phim_den(so_phim_trong_cum)))
    }

    fn tinh_so_phim_toan_cuc(&self, so_phim_trong_cum: i32) -> i32 {
        let cum = if self.cum_so > 0 {
            self.cum_so
        } else {
            self.base().get_name().to_string().parse::<i32>().unwrap_or(1)
        };
        (cum - 1) * 12 + (so_phim_trong_cum - 1)
    }

    fn tim_phim_duoi_chuot(&self, pos_chuot: Vector2) -> i32 {
        // Kiểm tra phím đen trước vì phím đen nằm đè lên phím trắng
        for &id in &[2, 4, 7, 9, 11] {
            if let Some(phim) = &self.cac_phim[(id - 1) as usize] {
                if phim.is_visible_in_tree() && phim.get_global_rect().has_point(pos_chuot) {
                    return id;
                }
            }
        }

        for &id in &[1, 3, 5, 6, 8, 10, 12] {
            if let Some(phim) = &self.cac_phim[(id - 1) as usize] {
                if phim.is_visible_in_tree() && phim.get_global_rect().has_point(pos_chuot) {
                    return id;
                }
            }
        }

        0
    }

    fn kich_hoat_bam_phim_chuot(&mut self, so_phim_trong_cum: i32) {
        self.phim_chuot_dang_bam = so_phim_trong_cum;
        let so_phim_midi = self.tinh_so_phim_toan_cuc(so_phim_trong_cum);
        if let Some(mut bp) = self.ban_phim_midi.clone() {
            bp.bind_mut().bam_phim_tu_chuot(so_phim_midi);
        }
    }

    #[func]
    pub fn nha_phim_chuot_hien_tai(&mut self) {
        if self.phim_chuot_dang_bam > 0 {
            let phim_cu = self.phim_chuot_dang_bam;
            self.phim_chuot_dang_bam = 0;
            let so_phim_midi = self.tinh_so_phim_toan_cuc(phim_cu);
            if let Some(mut bp) = self.ban_phim_midi.clone() {
                bp.bind_mut().tha_phim_tu_chuot(so_phim_midi);
            }
        }
    }

    #[func]
    pub fn to_mau_phim(&mut self, so_phim_trong_cum: i32, mau: Color) {
        // Giữ alpha = 1.0 để phím đen không bị trong suốt nhìn xuyên xuống phím trắng bên dưới
        let mau_ro = Color::from_rgba(mau.r, mau.g, mau.b, 1.0);
        self.dat_mau_phim(so_phim_trong_cum, mau_ro);
    }

    #[func]
    pub fn dung_to_mau_phim(&mut self, so_phim_trong_cum: i32) {
        self.dat_mau_phim(so_phim_trong_cum, Self::mau_mac_dinh(so_phim_trong_cum));
    }

    #[func]
    pub fn dung_to_tat_ca_phim(&mut self) {
        for so_phim in 1..=12 {
            self.dat_mau_phim(so_phim, Self::mau_mac_dinh(so_phim));
        }
    }

    #[func]
    pub fn bam_phim_thu(&mut self, so_phim: i32) {
        // Màu xanh dương rõ nét khi bấm (không bị mờ)
        self.dat_mau_phim(so_phim, Color::from_rgba(0.2, 0.55, 1.0, 1.0));
    }

    #[func]
    pub fn tha_phim_thu(&mut self, so_phim: i32) {
        self.dat_mau_phim(so_phim, Self::mau_mac_dinh(so_phim));
    }

    pub fn kiem_tra_hien_thi(&mut self, hien_thi_c: bool, hien_thi_all: bool) {
        let text_c: GString = GString::from(format!("C{}", self.cum_so));
        if let Some(mut label) = self.base().try_get_node_as::<Label>("p1") {
            label.set_text(&text_c);
            label.set_visible(hien_thi_c || hien_thi_all);
        }

        if let Some(mut cac_not_khac) = self.base().try_get_node_as::<Control>("cac_not_khac") {
            cac_not_khac.set_visible(hien_thi_all);
        }
    }
}

#[godot_api]
impl IControl for CumPhimDan {
    fn ready(&mut self) {
        self.ban_phim_midi = self.base().try_get_node_as::<BanPhimMidi>("..");
        self.base_mut().set_process_input(true);

        // Nạp sẵn 12 phím và tô màu mặc định ban đầu
        for i in 0..12 {
            self.cac_phim[i] = self
                .base()
                .try_get_node_as::<TextureRect>(&format!("{}", i + 1));
            self.dung_to_mau_phim((i + 1) as i32);
        }
    }

    fn input(&mut self, event: Gd<InputEvent>) {
        if event.try_cast::<InputEventMouse>().is_ok() {
            let cho_phep_bam_chuot: bool = self
                .ban_phim_midi
                .as_ref()
                .map(|ban_phim| ban_phim.bind().cho_phep_bam_chuot)
                .unwrap_or(false);

            if !cho_phep_bam_chuot {
                self.nha_phim_chuot_hien_tai();
                return;
            }

            let chuot_dang_bam: bool = Input::singleton().is_mouse_button_pressed(
                MouseButton::LEFT
            );

            if chuot_dang_bam {
                let pos: Vector2 = self.base().get_global_mouse_position();
                let phim_duoi_chuot: i32 = self.tim_phim_duoi_chuot(pos);

                if phim_duoi_chuot != self.phim_chuot_dang_bam {
                    self.nha_phim_chuot_hien_tai();

                    if phim_duoi_chuot > 0 {
                        self.kich_hoat_bam_phim_chuot(phim_duoi_chuot);
                    }
                }
            } else {
                self.nha_phim_chuot_hien_tai();
            }
        }
    }
}
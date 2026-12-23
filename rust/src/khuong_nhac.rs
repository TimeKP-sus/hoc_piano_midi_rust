use godot::builtin::{ Color, GString, Vector2 };
use godot::classes::{ Area2D, Control, IControl, PackedScene, Panel };
use godot::global::godot_print;
use godot::meta::ToGodot;
use godot::obj::{ Gd, GdMut, WithBaseField };
use godot::tools::try_load;
use godot::{ obj::Base, prelude::{ GodotClass, godot_api } };

use crate::check_ten_not;
use crate::not_nhac::NotNhac;
use crate::quan_ly_sheet::QuanLySheet;

pub const TOA_DO_X_DICH: f32 = 130.0;
pub const HIT_WINDOW_TRAI: f32 = TOA_DO_X_DICH - 35.0; // 95.0
pub const HIT_WINDOW_PHAI: f32 = TOA_DO_X_DICH + 22.0; // 152.0
pub const WAIT_MODE_X: f32 = 122.0;
const WAIT_HINT_X: f32 = 132.0;
const WAIT_HIT_MAX_X: f32 = WAIT_MODE_X + 6.0; // 128.0

const GIOI_HAN_TRAI: f32 = -100.0;
const GIOI_HAN_XOA: f32 = -50.0;
const GIOI_HAN_PHAI: f32 = 2100.0;


pub struct DuLieuNot {
    pub id_not: i32,
    pub mau_not: String,
    pub ten_not: GString,
    pub ten_khac: GString,
    pub hien_thi_ten_khac: bool,
    pub nhip_dich: f32,
    pub nhip_giu: f32,
    pub chuyen_not: i32,
    pub toa_do_y: f32,
    pub chieu_dai_duoi: f32,
    pub vi_tri_x: f32,
    pub dang_hien_thi: bool,
    pub da_vao_vung: bool,
    pub da_ra_vung: bool,
    pub da_duoc_danh: bool,
    pub dang_giu: bool,
    pub da_xoa: bool,
    pub not_node: Option<Gd<NotNhac>>,
}

#[derive(GodotClass)]
#[class(init, base = Control)]
pub struct KhuongNhac {
    #[base]
    base: Base<Control>,
    nut_scene: Option<Gd<PackedScene>>,
    area_nhan_not: Option<Gd<Area2D>>,
    quan_ly_sheet: Option<Gd<QuanLySheet>>,

    cac_not_trong_area: Vec<Gd<NotNhac>>,
    cac_not_trong_khuong: Vec<DuLieuNot>,
    node_pool: Vec<Gd<NotNhac>>,
    chi_so_dau: usize,
    so_not_con_lai: usize,
    tong_so_not_ban_dau: i32,

    #[export]
    pub cho_phep_xoa_not: bool,

    #[export]
    giu_lai_not: bool,

    thoi_gian_hien_tai: f32,
    toc_do_chung: f32,
    pub nhip_moi_o: i32,
    pub che_do_cho: bool,
}

#[godot_api]
impl KhuongNhac {
    #[signal]
    fn khuong_da_het_not();

    #[signal]
    fn not_bi_truot();

    #[signal]
    fn not_giu_hoan_thanh();

    #[signal]
    fn cap_nhat_mien_not(gia_tri_chuyen: i32);

    #[signal]
    fn not_vao_area(id_not: i32, mau_not: GString);

    #[signal]
    fn not_ra_area(id_not: i32);

    #[func]
    pub fn da_het_not(&self) -> bool {
        self.so_not_con_lai == 0
    }

    pub fn get_cac_not_trong_area(&mut self) -> Vec<Gd<NotNhac>> {
        if self.cho_phep_xoa_not {
            let mut ds = Vec::new();
            for du_lieu in &self.cac_not_trong_khuong[self.chi_so_dau..] {
                if du_lieu.da_xoa {
                    continue;
                }
                if du_lieu.vi_tri_x > HIT_WINDOW_PHAI && !du_lieu.da_vao_vung {
                    break;
                }
                if du_lieu.da_vao_vung && !du_lieu.da_ra_vung {
                    if let Some(node) = &du_lieu.not_node {
                        if node.is_instance_valid() {
                            ds.push(node.clone());
                        }
                    }
                }
            }
            return ds;
        }
        self.cac_not_trong_area.retain(|not| not.is_instance_valid());
        self.cac_not_trong_area.clone()
    }

    pub fn get_tat_ca_not(&mut self) -> Vec<Gd<NotNhac>> {
        self.cac_not_trong_khuong[self.chi_so_dau..]
            .iter()
            .filter(|du_lieu| !du_lieu.da_xoa && du_lieu.dang_hien_thi)
            .filter_map(|du_lieu| {
                du_lieu
                    .not_node
                    .as_ref()
                    .filter(|n| n.is_instance_valid())
                    .cloned()
            })
            .collect()
    }

    #[func]
    pub fn get_tong_so_not(&self) -> i32 {
        self.tong_so_not_ban_dau
    }

    /// Kiểm tra không cấp phát bộ nhớ (zero-allocation) xem có nốt chưa đánh nào đang chờ ở vạch chế độ chờ không.
    pub fn co_not_dang_cho(&self) -> bool {
        for du_lieu in &self.cac_not_trong_khuong[self.chi_so_dau..] {
            if du_lieu.da_xoa {
                continue;
            }
            if du_lieu.vi_tri_x > WAIT_MODE_X {
                break;
            }
            if du_lieu.id_not != 100
                && !du_lieu.da_duoc_danh
                && du_lieu.da_vao_vung
                && !du_lieu.da_ra_vung
                && du_lieu.vi_tri_x <= WAIT_MODE_X
            {
                return true;
            }
        }
        false
    }

    pub fn set_che_do_cho(&mut self, bat: bool) {
        self.che_do_cho = bat;
    }

    /// Tìm nốt sớm nhất khớp `so_phim` trong vùng đánh (không cấp phát Vec, không bind mọi nốt).
    /// Khi `dang_cho_phim == true`, chỉ chấp nhận nốt đang đứng chờ tại vạch (`vi_tri_x <= WAIT_HIT_MAX_X`),
    /// tránh bắt nhầm nốt kế tiếp nằm phía sau bên phải.
    pub fn xem_not_som_nhat_trong_vung(&self, so_phim: i32, dang_cho_phim: bool) -> Option<(usize, f32, f32)> {
        let gioi_han_phai = if dang_cho_phim {
            WAIT_HIT_MAX_X
        } else {
            HIT_WINDOW_PHAI
        };
        for (offset, du_lieu) in self.cac_not_trong_khuong[self.chi_so_dau..].iter().enumerate() {
            if du_lieu.da_xoa {
                continue;
            }
            if du_lieu.vi_tri_x > gioi_han_phai && !du_lieu.da_vao_vung {
                break;
            }
            if du_lieu.id_not == so_phim
                && !du_lieu.da_duoc_danh
                && du_lieu.vi_tri_x >= HIT_WINDOW_TRAI
                && du_lieu.vi_tri_x <= gioi_han_phai
            {
                return Some((self.chi_so_dau + offset, du_lieu.vi_tri_x, du_lieu.chieu_dai_duoi));
            }
        }
        None
    }

    /// Kiểm tra không cấp phát bộ nhớ xem hiện có nốt chưa đánh nào đang nằm trong vùng đánh không.
    pub fn co_not_trong_vung(&self) -> bool {
        for du_lieu in &self.cac_not_trong_khuong[self.chi_so_dau..] {
            if du_lieu.da_xoa {
                continue;
            }
            if du_lieu.vi_tri_x > HIT_WINDOW_PHAI && !du_lieu.da_vao_vung {
                break;
            }
            if du_lieu.id_not != 100
                && !du_lieu.da_duoc_danh
                && du_lieu.vi_tri_x >= HIT_WINDOW_TRAI
                && du_lieu.vi_tri_x <= HIT_WINDOW_PHAI
            {
                return true;
            }
        }
        false
    }

    pub fn xac_nhan_danh_not_tai(&mut self, index: usize) {
        if let Some(du_lieu) = self.cac_not_trong_khuong.get_mut(index) {
            du_lieu.da_duoc_danh = true;
            du_lieu.dang_giu = true;
            if let Some(node) = du_lieu.not_node.as_mut() {
                if node.is_instance_valid() {
                    node.bind_mut().bat_dau_giu();
                }
            }
        }
    }

    /// Tìm nốt sớm nhất đang được giữ khớp `so_phim` và kết thúc giữ.
    /// Trả về `Some((vi_tri_x, chieu_dai_duoi))` nếu tìm thấy.
    pub fn xem_not_dang_giu(&self, so_phim: i32) -> Option<(usize, f32, f32)> {
        for (offset, du_lieu) in self.cac_not_trong_khuong[self.chi_so_dau..].iter().enumerate() {
            if du_lieu.da_xoa {
                continue;
            }
            if du_lieu.vi_tri_x > GIOI_HAN_PHAI && !du_lieu.dang_hien_thi {
                break;
            }
            if du_lieu.id_not == so_phim && du_lieu.dang_giu {
                return Some((self.chi_so_dau + offset, du_lieu.vi_tri_x, du_lieu.chieu_dai_duoi));
            }
        }
        None
    }

    pub fn xac_nhan_nha_not_tai(&mut self, index: usize) {
        if let Some(du_lieu) = self.cac_not_trong_khuong.get_mut(index) {
            du_lieu.dang_giu = false;
            if let Some(node) = du_lieu.not_node.as_mut() {
                if node.is_instance_valid() {
                    node.bind_mut().ket_thuc_giu();
                }
            }
        }
    }

    /// Kiểm tra xem còn nốt nào chưa đánh cùng `id_not` trong vùng đánh không (dùng để tô màu phím).
    pub fn tim_mau_not_con_lai_trong_vung(&self, id_not: i32) -> Option<String> {
        for du_lieu in &self.cac_not_trong_khuong[self.chi_so_dau..] {
            if du_lieu.da_xoa {
                continue;
            }
            if du_lieu.vi_tri_x > HIT_WINDOW_PHAI && !du_lieu.da_vao_vung {
                break;
            }
            if du_lieu.id_not == id_not
                && !du_lieu.da_duoc_danh
                && du_lieu.da_vao_vung
                && !du_lieu.da_ra_vung
            {
                return Some(du_lieu.mau_not.clone());
            }
        }
        None
    }

    /// Thu thập các cặp `(id_not, mau_not)` chưa đánh trong vùng đánh (khi bật tô màu phím).
    pub fn thu_thap_not_to_mau_trong_vung(&self, out: &mut Vec<(i32, String)>) {
        for du_lieu in &self.cac_not_trong_khuong[self.chi_so_dau..] {
            if du_lieu.da_xoa {
                continue;
            }
            if du_lieu.vi_tri_x > HIT_WINDOW_PHAI && !du_lieu.da_vao_vung {
                break;
            }
            if du_lieu.id_not != 100
                && !du_lieu.da_duoc_danh
                && du_lieu.da_vao_vung
                && !du_lieu.da_ra_vung
            {
                out.push((du_lieu.id_not, du_lieu.mau_not.clone()));
            }
        }
    }

    /// Quy đổi độ lệch bán âm sang ký hiệu ngắn gọn, dễ nhìn:
    /// - Nhích 1 bán âm: "1⬈" hoặc "1⬊"
    /// - Dưới 1 cụm (< 10 bán âm): tính theo số phím trắng "1t⬈" .. "5t⬈"
    /// - Từ 1 cụm trở lên (>= 10 bán âm): làm tròn thẳng theo cụm "1c⬈", "2c⬊", "3c⬈"
    fn dinh_dang_chuyen_mien(chuyen_not: i32) -> String {
        if chuyen_not == 0 {
            return String::new();
        }

        let mui_ten = if chuyen_not > 0 { "⬈" } else { "⬊" };
        let so_ban_am = chuyen_not.abs();

        if so_ban_am == 1 {
            return format!("1{}", mui_ten);
        }

        if so_ban_am >= 10 {
            let so_cum = ((so_ban_am as f32) / 12.0).round() as i32;
            return format!("{}c{}", so_cum.max(1), mui_ten);
        }

        let so_phim_trang = match so_ban_am {
            2 => 1,
            3 | 4 => 2,
            5 | 6 => 3,
            7 => 4,
            8 | 9 => 5,
            _ => 1,
        };
        format!("{}t{}", so_phim_trang, mui_ten)
    }

    #[func]
    pub fn dat_hien_thi_ten_khac(&mut self, hien_thi: bool) {
        for du_lieu in &mut self.cac_not_trong_khuong[self.chi_so_dau..] {
            if du_lieu.da_xoa || du_lieu.id_not == 100 {
                continue;
            }
            du_lieu.hien_thi_ten_khac = hien_thi;
            if let Some(node) = du_lieu.not_node.as_mut() {
                if node.is_instance_valid() {
                    node.bind_mut().set_hien_thi_ten_khac(hien_thi);
                }
            }
        }
    }

    fn phan_tich_not(
        id_not: i32,
        mien_bat_dau: i32,
        chuyen_not: i32,
        dung_giang: bool
    ) -> (String, f32) {
        if id_not == 100 {
            let ten: String = Self::dinh_dang_chuyen_mien(chuyen_not);
            return (ten, -6.0);
        }

        let ten_not = check_ten_not::chuyen_id_thanh_ten(id_not, dung_giang).to_string();

        let hang_not = check_ten_not::id_sang_hang_phim_trang(id_not, dung_giang);
        let hang_mien_bat_dau = check_ten_not::id_sang_hang_phim_trang(mien_bat_dau, false);
        let vi_tri_so = (16 - (hang_not - hang_mien_bat_dau)).clamp(0, 16);

        let toa_do_y_goc: f32 = match vi_tri_so {
            0 => -10.0,
            1 => 2.0,
            2 => 14.0,
            3 => 28.0,
            4 => 40.0,
            5 => 52.0,
            6 => 65.0,
            7 => 79.0,
            8 => 90.0,
            9 => 105.0,
            10 => 117.0,
            11 => 129.0,
            12 => 142.0,
            13 => 155.0,
            14 => 167.0,
            15 => 182.0,
            16 => 196.0,
            _ => 210.0,
        };

        let do_lech_y: f32 = match check_ten_not::kiem_tra_ten_not_thang_giang(&ten_not) {
            check_ten_not::LoaiDauHoa::Thang => 0.0,
            check_ten_not::LoaiDauHoa::Giang => 0.0,
            check_ten_not::LoaiDauHoa::BinhThuong => 0.0,
        };

        (ten_not, toa_do_y_goc + do_lech_y)
    }

    fn tao_node_not_moi(&mut self, du_lieu: &DuLieuNot) -> Option<Gd<NotNhac>> {
        if du_lieu.id_not != 100 {
            while let Some(mut node) = self.node_pool.pop() {
                if node.is_instance_valid() {
                    node.bind_mut().tai_su_dung(
                        du_lieu.id_not,
                        &du_lieu.mau_not,
                        du_lieu.nhip_dich,
                        du_lieu.nhip_giu,
                        du_lieu.chuyen_not,
                        du_lieu.ten_not.clone(),
                        du_lieu.ten_khac.clone(),
                        du_lieu.hien_thi_ten_khac,
                        du_lieu.chieu_dai_duoi,
                    );
                    return Some(node);
                }
            }
        }

        let scene: &Gd<PackedScene> = self.nut_scene.as_ref()?;
        let mut not_nhac: Gd<NotNhac> = scene.try_instantiate_as::<NotNhac>()?;

        if du_lieu.id_not == 100 {
            {
                let mut not_bind: GdMut<'_, NotNhac> = not_nhac.bind_mut();
                not_bind.set_id_not(100);
                not_bind.set_nhip_dich(du_lieu.nhip_dich);
                not_bind.set_nhip_giu_goc(du_lieu.nhip_giu);
                not_bind.set_chuyen_not(du_lieu.chuyen_not);
                not_bind.set_ten_not(du_lieu.ten_not.clone());
                not_bind.set_chieu_dai_duoi(-1.0);
                not_bind.bien_thanh_vach_canh_bao();
            }
            not_nhac.set_monitoring(false);
            not_nhac.set_monitorable(false);
            not_nhac.set_visible(false);
            self.base_mut().add_child(&not_nhac);
            return Some(not_nhac);
        }

        // Thêm vào cây trước để NotNhac::ready() lưu lại kích thước Panel/Label gốc từ .tscn,
        not_nhac.set_monitoring(false);
        not_nhac.set_monitorable(false);
        not_nhac.set_visible(false);
        self.base_mut().add_child(&not_nhac);

        not_nhac.bind_mut().tai_su_dung(
            du_lieu.id_not,
            &du_lieu.mau_not,
            du_lieu.nhip_dich,
            du_lieu.nhip_giu,
            du_lieu.chuyen_not,
            du_lieu.ten_not.clone(),
            du_lieu.ten_khac.clone(),
            du_lieu.hien_thi_ten_khac,
            du_lieu.chieu_dai_duoi,
        );
        Some(not_nhac)
    }

    fn thu_hoi_node_not(&mut self, id_not: i32, mut node: Gd<NotNhac>) {
        if !node.is_instance_valid() {
            return;
        }
        if id_not != 100 && self.cho_phep_xoa_not {
            node.bind_mut().huy_tween_hien_tai();
            node.set_visible(false);
            node.set_monitorable(false);
            self.node_pool.push(node);
        } else {
            node.queue_free();
        }
    }

    #[func]
    pub fn tao_not(
        &mut self,
        id_not: i32,
        mau_not: String,
        nhip_dich: f32,
        nhip_giu: f32,
        chuyen_not: i32,
        mien_bat_dau: i32,
        toc_do_chung: f32,
        dung_giang: bool,
        ten_khac: String,
        hien_thi_ten_khac: bool
    ) {
        let (ten_not_str, toa_do_y) = Self::phan_tich_not(id_not, mien_bat_dau, chuyen_not, dung_giang);
        let ten_not: GString = ten_not_str.into();
        let ten_khac_gs: GString = ten_khac.into();
        let chieu_dai_duoi: f32 = if nhip_giu > 0.0 && id_not != 100 {
            nhip_giu * toc_do_chung
        } else {
            -1.0
        };

        let mut not_node: Option<Gd<NotNhac>> = None;

        // Ở chế độ soạn thảo (TaoSheet), khởi tạo node ngay để tương thích chọn/sửa vật lý.
        // Ở chế độ chơi (cho_phep_xoa_not == true), chỉ lưu dữ liệu thuần Rust và cấp phát lười từ pool khi nốt vào màn hình.
        if !self.cho_phep_xoa_not {
            let Some(scene) = &self.nut_scene else {
                return;
            };
            let Some(mut not_nhac) = scene.try_instantiate_as::<NotNhac>() else {
                return;
            };

            {
                let mut not_bind: GdMut<'_, NotNhac> = not_nhac.bind_mut();
                not_bind.set_id_not(id_not);
                not_bind.set_nhip_dich(nhip_dich);
                not_bind.set_nhip_giu_goc(nhip_giu);
                not_bind.set_chuyen_not(chuyen_not);
                not_bind.set_ten_not(ten_not.clone());
                not_bind.set_ten_khac(ten_khac_gs.clone());
                not_bind.set_hien_thi_ten_khac(hien_thi_ten_khac);
                not_bind.set_chieu_dai_duoi(chieu_dai_duoi);

                if id_not == 100 {
                    not_bind.bien_thanh_vach_canh_bao();
                } else {
                    not_bind.set_mau_not(&mau_not);
                }
            }

            if chieu_dai_duoi > 0.0 {
                if let Some(mut panel) = not_nhac.try_get_node_as::<Panel>("nen") {
                    let mut size: Vector2 = panel.get_size();
                    size.x += chieu_dai_duoi;
                    panel.set_size(size);
                }
            }

            not_nhac.set_position(Vector2::new(2040.0, toa_do_y));
            not_nhac.set_monitoring(false);
            not_nhac.set_monitorable(false);
            not_nhac.set_visible(false);
            self.base_mut().add_child(&not_nhac);
            not_node = Some(not_nhac);
        }

        if id_not != 100 {
            self.tong_so_not_ban_dau += 1;
        }
        self.so_not_con_lai += 1;

        self.cac_not_trong_khuong.push(DuLieuNot {
            id_not,
            mau_not,
            ten_not,
            ten_khac: ten_khac_gs,
            hien_thi_ten_khac,
            nhip_dich,
            nhip_giu,
            chuyen_not,
            toa_do_y,
            chieu_dai_duoi,
            vi_tri_x: 2040.0,
            dang_hien_thi: false,
            da_vao_vung: false,
            da_ra_vung: false,
            da_duoc_danh: id_not == 100,
            dang_giu: false,
            da_xoa: false,
            not_node,
        });
    }

    #[func]
    pub fn xu_ly_di_chuyen_not(&mut self, thoi_gian_hien_tai: f32, toc_do_chung: f32) {
        self.thoi_gian_hien_tai = thoi_gian_hien_tai;
        self.toc_do_chung = toc_do_chung;
        self.base_mut().queue_redraw();

        let so_luong_truoc: usize = self.so_not_con_lai;
        let cho_phep_xoa: bool = self.cho_phep_xoa_not;
        let tong_len: usize = self.cac_not_trong_khuong.len();

        let mut i = self.chi_so_dau;
        while i < tong_len {
            if self.cac_not_trong_khuong[i].da_xoa {
                i += 1;
                continue;
            }

            let vi_tri_x: f32 =
                TOA_DO_X_DICH + (self.cac_not_trong_khuong[i].nhip_dich - thoi_gian_hien_tai) * toc_do_chung;
            self.cac_not_trong_khuong[i].vi_tri_x = vi_tri_x;

            let do_dai: f32 = self.cac_not_trong_khuong[i].chieu_dai_duoi.max(0.0);
            let toa_do_cuoi_x: f32 = vi_tri_x + do_dai;

            // Dừng sớm vì danh sách đã được sắp xếp theo nhip_dich tăng dần
            if vi_tri_x > GIOI_HAN_PHAI && !self.cac_not_trong_khuong[i].dang_hien_thi {
                break;
            }

            // 1. Xử lý sự kiện vùng đánh thuần toán học Rust (không phụ thuộc PhysicsServer2D / Area2D)
            if cho_phep_xoa {
                let id_not = self.cac_not_trong_khuong[i].id_not;
                if id_not == 100 {
                    if !self.cac_not_trong_khuong[i].da_vao_vung && vi_tri_x <= TOA_DO_X_DICH {
                        self.cac_not_trong_khuong[i].da_vao_vung = true;
                        let gia_tri_chuyen = self.cac_not_trong_khuong[i].chuyen_not;
                        if gia_tri_chuyen != 0 {
                            self.base_mut().call_deferred(
                                "emit_signal",
                                &[
                                    "cap_nhat_mien_not".to_variant(),
                                    gia_tri_chuyen.to_variant(),
                                ],
                            );
                        }
                    }
                } else {
                    // Nốt bước vào vùng đánh (ở chế độ chờ thu hẹp ngưỡng phải để không sáng/bắt nhầm nốt kế tiếp)
                    let nguong_vao_vung = if self.che_do_cho {
                        WAIT_HINT_X
                    } else {
                        HIT_WINDOW_PHAI
                    };
                    if !self.cac_not_trong_khuong[i].da_vao_vung && vi_tri_x <= nguong_vao_vung {
                        self.cac_not_trong_khuong[i].da_vao_vung = true;
                        let mau_str = GString::from(&self.cac_not_trong_khuong[i].mau_not);
                        self.base_mut().call_deferred(
                            "emit_signal",
                            &[
                                "not_vao_area".to_variant(),
                                id_not.to_variant(),
                                mau_str.to_variant(),
                            ],
                        );
                    }

                    // Nốt giữ dài đã được giữ trọn tới vạch đích -> Tự động hoàn thành điểm Tốt
                    if self.cac_not_trong_khuong[i].dang_giu
                        && self.cac_not_trong_khuong[i].chieu_dai_duoi >= 0.0
                        && toa_do_cuoi_x <= TOA_DO_X_DICH
                    {
                        self.cac_not_trong_khuong[i].dang_giu = false;
                        if let Some(node) = self.cac_not_trong_khuong[i].not_node.as_mut() {
                            if node.is_instance_valid() {
                                node.bind_mut().ket_thuc_giu();
                            }
                        }
                        self.base_mut().call_deferred(
                            "emit_signal",
                            &["not_giu_hoan_thanh".to_variant()],
                        );
                    }

                    // Nốt đi qua khỏi vùng đánh bên trái
                    if !self.cac_not_trong_khuong[i].da_ra_vung && vi_tri_x < HIT_WINDOW_TRAI {
                        self.cac_not_trong_khuong[i].da_ra_vung = true;
                        if !self.cac_not_trong_khuong[i].da_duoc_danh {
                            self.cac_not_trong_khuong[i].da_duoc_danh = true;
                            if let Some(node) = self.cac_not_trong_khuong[i].not_node.as_mut() {
                                if node.is_instance_valid() {
                                    node.bind_mut().da_danh_trat();
                                }
                            }
                            self.base_mut().call_deferred(
                                "emit_signal",
                                &["not_bi_truot".to_variant()],
                            );
                        }
                        self.base_mut().call_deferred(
                            "emit_signal",
                            &["not_ra_area".to_variant(), id_not.to_variant()],
                        );
                    }
                }

                // 2. Thu hồi nốt đã trôi qua bên trái vào pool (không queue_free liên tục)
                if toa_do_cuoi_x < GIOI_HAN_XOA {
                    self.cac_not_trong_khuong[i].da_xoa = true;
                    self.cac_not_trong_khuong[i].dang_hien_thi = false;
                    self.so_not_con_lai = self.so_not_con_lai.saturating_sub(1);
                    let id_not = self.cac_not_trong_khuong[i].id_not;
                    if let Some(node) = self.cac_not_trong_khuong[i].not_node.take() {
                        self.thu_hoi_node_not(id_not, node);
                    }
                    i += 1;
                    continue;
                }
            }

            // 3. CULLING & LAZY POOLING: Chỉ lấy node từ pool và cập nhật tọa độ khi nằm trong màn hình
            let trong_man_hinh: bool = toa_do_cuoi_x >= GIOI_HAN_TRAI && vi_tri_x <= GIOI_HAN_PHAI;

            if trong_man_hinh {
                if self.cac_not_trong_khuong[i].not_node.is_none() {
                    // Cấp phát lười từ node pool
                    let node_moi = {
                        // Tạm mượn thông tin bất biến để tạo/lấy node
                        let du_lieu_ref = &self.cac_not_trong_khuong[i];
                        let snapshot = DuLieuNot {
                            id_not: du_lieu_ref.id_not,
                            mau_not: du_lieu_ref.mau_not.clone(),
                            ten_not: du_lieu_ref.ten_not.clone(),
                            ten_khac: du_lieu_ref.ten_khac.clone(),
                            hien_thi_ten_khac: du_lieu_ref.hien_thi_ten_khac,
                            nhip_dich: du_lieu_ref.nhip_dich,
                            nhip_giu: du_lieu_ref.nhip_giu,
                            chuyen_not: du_lieu_ref.chuyen_not,
                            toa_do_y: du_lieu_ref.toa_do_y,
                            chieu_dai_duoi: du_lieu_ref.chieu_dai_duoi,
                            vi_tri_x: du_lieu_ref.vi_tri_x,
                            dang_hien_thi: false,
                            da_vao_vung: false,
                            da_ra_vung: false,
                            da_duoc_danh: du_lieu_ref.da_duoc_danh,
                            dang_giu: du_lieu_ref.dang_giu,
                            da_xoa: false,
                            not_node: None,
                        };
                        self.tao_node_not_moi(&snapshot)
                    };
                    self.cac_not_trong_khuong[i].not_node = node_moi;
                }

                let toa_do_y = self.cac_not_trong_khuong[i].toa_do_y;
                let can_bat_hien = !self.cac_not_trong_khuong[i].dang_hien_thi;
                if let Some(node) = self.cac_not_trong_khuong[i].not_node.as_mut() {
                    if can_bat_hien {
                        node.set_visible(true);
                        if !cho_phep_xoa {
                            node.set_monitorable(true);
                        }
                    }
                    node.set_position(Vector2::new(vi_tri_x.round(), toa_do_y));
                }
                if can_bat_hien {
                    self.cac_not_trong_khuong[i].dang_hien_thi = true;
                }
            } else if self.cac_not_trong_khuong[i].dang_hien_thi {
                self.cac_not_trong_khuong[i].dang_hien_thi = false;
                if let Some(node) = self.cac_not_trong_khuong[i].not_node.as_mut() {
                    node.set_visible(false);
                    if !cho_phep_xoa {
                        node.set_monitorable(false);
                    }
                }
            }

            i += 1;
        }

        // Tịnh tiến con trỏ cửa sổ trượt qua các nốt đã xóa ở đầu danh sách
        while self.chi_so_dau < tong_len && self.cac_not_trong_khuong[self.chi_so_dau].da_xoa {
            self.chi_so_dau += 1;
        }

        if cho_phep_xoa && so_luong_truoc > 0 && self.so_not_con_lai == 0 {
            godot_print!("Khuông nhạc đã hết nốt!");
            self.base_mut().call_deferred("emit_signal", &["khuong_da_het_not".to_variant()]);
        }
    }

    #[func]
    pub fn kiem_tra_not_vao(&mut self, area: Gd<Area2D>) {
        // Trong chế độ chơi, sự kiện vùng đánh được xử lý thuần toán học trong xu_ly_di_chuyen_not
        if self.cho_phep_xoa_not {
            return;
        }
        let Ok(not_nhac) = area.try_cast::<NotNhac>() else {
            return;
        };

        let (id, mau_str) = {
            let b: godot::prelude::GdRef<'_, NotNhac> = not_nhac.bind();
            (b.get_id_not(), GString::from(b.get_mau_not()))
        };
        self.cac_not_trong_area.push(not_nhac);

        if id != 100 {
            self.base_mut().emit_signal("not_vao_area", &[id.to_variant(), mau_str.to_variant()]);
        }
    }

    #[func]
    pub fn kiem_tra_not_ra(&mut self, area: Gd<Area2D>) {
        if self.cho_phep_xoa_not {
            return;
        }
        let Ok(not_nhac) = area.try_cast::<NotNhac>() else {
            return;
        };
        let id: i32 = not_nhac.bind().get_id_not();

        if !self.giu_lai_not {
            if let Some(index) = self.cac_not_trong_area.iter().position(|node| node == &not_nhac) {
                self.cac_not_trong_area.swap_remove(index);
            }
        }

        if id != 100 {
            self.base_mut().emit_signal("not_ra_area", &[id.to_variant()]);
        }
    }

    // Xóa sạch các node nốt nhạc cũ trên khuông trước khi vẽ lại
    #[func]
    pub fn xoa_tat_ca_not(&mut self) {
        for mut du_lieu in self.cac_not_trong_khuong.drain(..) {
            if let Some(mut node) = du_lieu.not_node.take() {
                if node.is_instance_valid() {
                    node.queue_free();
                }
            }
        }
        for mut node in self.node_pool.drain(..) {
            if node.is_instance_valid() {
                node.queue_free();
            }
        }
        self.cac_not_trong_area.clear();
        self.chi_so_dau = 0;
        self.so_not_con_lai = 0;
        self.tong_so_not_ban_dau = 0;
        self.base_mut().queue_redraw();
    }

    #[func]
    pub fn cap_nhat_vi_tri_soan(&mut self, nhip_hien_tai: f32, toc_do_chung: f32) {
        self.thoi_gian_hien_tai = nhip_hien_tai;
        self.toc_do_chung = toc_do_chung;
        self.base_mut().queue_redraw();

        for du_lieu in &mut self.cac_not_trong_khuong {
            let vi_tri_x = TOA_DO_X_DICH + (du_lieu.nhip_dich - nhip_hien_tai) * toc_do_chung;
            du_lieu.vi_tri_x = vi_tri_x;
            let do_dai = du_lieu.chieu_dai_duoi.max(0.0);
            let toa_do_cuoi_x = vi_tri_x + do_dai;

            let trong_man_hinh = toa_do_cuoi_x >= GIOI_HAN_TRAI && vi_tri_x <= GIOI_HAN_PHAI;

            if trong_man_hinh {
                if let Some(node) = du_lieu.not_node.as_mut() {
                    if !du_lieu.dang_hien_thi {
                        du_lieu.dang_hien_thi = true;
                        node.set_visible(true);
                        node.set_monitorable(true);
                    }
                    node.set_position(Vector2::new(vi_tri_x.round(), du_lieu.toa_do_y));
                }
            } else if du_lieu.dang_hien_thi {
                du_lieu.dang_hien_thi = false;
                if let Some(node) = du_lieu.not_node.as_mut() {
                    node.set_visible(false);
                    node.set_monitorable(false);
                }
            }
        }
    }

    #[func]
    pub fn het_not_trong_khuong(&mut self) {
        self.base_mut().call_deferred("emit_signal", &["khuong_da_het_not".to_variant()]);
    }

    #[func]
    pub fn get_khoang_ten_not_hien_tai(&self) -> GString {
        let Some(not_dau) = self.cac_not_trong_khuong.first() else {
            return "Trống".into();
        };
        let Some(not_cuoi) = self.cac_not_trong_khuong.last() else {
            return "Trống".into();
        };
        format!("{} -> {}", not_dau.ten_not, not_cuoi.ten_not).into()
    }
}

#[godot_api]
impl IControl for KhuongNhac {
    fn ready(&mut self) {
        self.nut_scene = try_load::<PackedScene>("res://scene/not.tscn").ok();
        self.quan_ly_sheet = self.base().try_get_node_as::<QuanLySheet>("..");
        self.area_nhan_not = self.base().try_get_node_as::<Area2D>("NhanDien");
    }

    fn draw(&mut self) {
        if self.toc_do_chung <= 0.0 || self.nhip_moi_o <= 0 {
            return;
        }
        let nhip_min: f32 = self.thoi_gian_hien_tai + (-50.0 - TOA_DO_X_DICH) / self.toc_do_chung;
        let nhip_max: f32 = self.thoi_gian_hien_tai + (2040.0 - TOA_DO_X_DICH) / self.toc_do_chung;

        let o_bat_dau: i32 = ((nhip_min / (self.nhip_moi_o as f32)).floor() as i32).max(0);
        let o_ket_thuc: i32 = (nhip_max / (self.nhip_moi_o as f32)).ceil() as i32;
        let mau_sac: Color = Color::from_rgba(0.7, 0.7, 0.7, 0.7);
        let do_day: f32 = 2.0;

        for i in o_bat_dau..=o_ket_thuc {
            let nhip = (i * self.nhip_moi_o) as f32;
            let vi_tri_x = TOA_DO_X_DICH + (nhip - self.thoi_gian_hien_tai) * self.toc_do_chung;

            let diem_bat_dau: Vector2 = Vector2::new(vi_tri_x, 0.0);
            let diem_ket_thuc: Vector2 = Vector2::new(vi_tri_x, 210.0);
            self.base_mut().draw_line_ex(diem_bat_dau, diem_ket_thuc, mau_sac).width(do_day).done();
        }
    }
}

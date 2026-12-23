use std::collections::{ BTreeMap, HashSet };

use godot::builtin::{ Callable, Color, GString, NodePath, PackedByteArray, Variant };
use godot::classes::{
    AudioStream, AudioStreamMp3, AudioStreamOggVorbis, AudioStreamPlayer2D,
    Button, CheckButton, Control, FileAccess, IControl, Label, Object, ResourceLoader,
    TranslationServer,
};
use godot::meta::ToGodot;
use godot::obj::{ Gd, GdRef, NewGd, WithBaseField };
use godot::{ obj::Base, prelude::{ GodotClass, godot_api } };

use crate::ban_phim_midi::BanPhimMidi;
use crate::ban_tay::BanTay;
use crate::doc_sheet_json;
use crate::du_lieu_lich_su::DuLieuLichSu;
use crate::khuong_nhac::{ KhuongNhac, TOA_DO_X_DICH };
use crate::quan_ly_sheet::QuanLySheet;

const NGUONG_LECH_AUDIO_GIAY: f32 = 0.12;
const MAU_PHIM_SAI: Color = Color::from_rgba(1.0, 0.08, 0.08, 1.0);

#[derive(GodotClass)]
#[class(init, base = Control)]
pub struct ChoiSheet {
    #[base]
    base: Base<Control>,
    diem: i32,
    diem_ky_luc: i32,
    ban_phim_midi_node: Option<Gd<BanPhimMidi>>,
    ban_tay_node: Option<Gd<BanTay>>,
    quan_ly_sheet_node: Option<Gd<QuanLySheet>>,
    nhac_player: Option<Gd<AudioStreamPlayer2D>>,
    loi_player: Option<Gd<AudioStreamPlayer2D>>,
    diem_label: Option<Gd<Label>>,
    ghi_chu_label: Option<Gd<Label>>,

    #[export]
    ten_bai_hat_label: Option<Gd<Label>>,
    #[export]
    tac_gia_label: Option<Gd<Label>>,
    #[export]
    nguoi_tao_label: Option<Gd<Label>>,
    #[export]
    che_do_choi_thu: bool,
    #[export]
    phan_luyen_tap: bool,
    #[export]
    duong_dan_bai_hoc: GString,
    #[export]
    kiem_tra_bam_sai_phim: bool,

    cho_phep_phat_nhac: bool,
    cho_phep_phat_loi: bool,
    co_stream_nhac: bool,
    co_stream_loi: bool,
    da_bat_dau_nhac: bool,
    da_bat_dau_loi: bool,
    ti_le_toc_do_audio_cu: f32,

    cac_ghi_chu: BTreeMap<String, String>,
    cac_ghi_chu_da_sap_xep: Vec<(f32, String)>,
    chi_so_ghi_chu_hien_tai: Option<usize>,
    da_xoa_ghi_chu: bool,

    so_phim_tot: i32,
    so_phim_kha: i32,
    so_phim_truot: i32,
    so_phim_sai: i32,
    cac_phim_to_sai: HashSet<i32>,
}

#[godot_api]
impl ChoiSheet {
    #[signal]
    fn phim_bi_bam_sai(so_phim: i32, tong_so_phim_sai: i32);

    #[func]
    pub fn get_diem(&self) -> i32 {
        self.diem
    }
    #[func]
    pub fn get_so_phim_tot(&self) -> i32 {
        self.so_phim_tot
    }
    #[func]
    pub fn get_so_phim_kha(&self) -> i32 {
        self.so_phim_kha
    }
    #[func]
    pub fn get_so_phim_truot(&self) -> i32 {
        self.so_phim_truot
    }
    #[func]
    pub fn get_so_phim_sai(&self) -> i32 {
        self.so_phim_sai
    }
    #[func]
    pub fn bat_tat_kiem_tra_bam_sai_phim(&mut self, bat: bool) {
        self.kiem_tra_bam_sai_phim = bat;
        if !bat {
            self.xoa_to_mau_cac_phim_sai();
        }
    }

    /// Tải file âm thanh hỗ trợ cả file trong gói res:// và file nằm ngoài thư mục khi xuất game
    fn tai_audio_stream(duong_dan: &str) -> Option<Gd<AudioStream>> {
        let p: &str = duong_dan.trim();
        if p.is_empty() {
            return None;
        }
        let lower: String = p.to_lowercase();
        if lower.ends_with(".mp3") {
            let bytes: PackedByteArray = FileAccess::get_file_as_bytes(p);
            if !bytes.is_empty() {
                let mut stream = AudioStreamMp3::new_gd();
                stream.set_data(&bytes);
                return Some(stream.upcast::<AudioStream>());
            }
        } else if lower.ends_with(".ogg") {
            if let Some(stream) = AudioStreamOggVorbis::load_from_file(p) {
                return Some(stream.upcast::<AudioStream>());
            }
        }
        ResourceLoader::singleton()
            .load(p)
            .and_then(|res| res.try_cast::<AudioStream>().ok())
    }

    fn thiet_lap_am_thanh_bai_hat(&mut self) {
        self.co_stream_nhac = false;
        self.co_stream_loi = false;
        self.da_bat_dau_nhac = false;
        self.da_bat_dau_loi = false;

        let (path_nhac, path_loi, bpm_ht, bpm_goc) = if let Some(qls) = self.quan_ly_sheet_node.as_ref() {
            let b = qls.bind();
            (
                b.get_duong_dan_nhac().to_string(),
                b.get_duong_dan_loi().to_string(),
                b.bpm,
                b.get_bpm_goc(),
            )
        } else {
            return;
        };

        let ti_le_toc_do = if bpm_goc > 0.0 && bpm_ht > 0.0 {
            (bpm_ht / bpm_goc).clamp(0.25, 4.0)
        } else {
            1.0
        };
        self.ti_le_toc_do_audio_cu = ti_le_toc_do;

        if let Some(np) = self.nhac_player.as_mut() {
            np.stop();
            if let Some(stream) = Self::tai_audio_stream(&path_nhac) {
                np.set_stream(&stream);
                np.set_pitch_scale(ti_le_toc_do);
                self.co_stream_nhac = true;
            }
        }

        if let Some(lp) = self.loi_player.as_mut() {
            lp.stop();
            if let Some(stream) = Self::tai_audio_stream(&path_loi) {
                lp.set_stream(&stream);
                lp.set_pitch_scale(ti_le_toc_do);
                self.co_stream_loi = true;
            }
        }
    }

    #[inline]
    fn tinh_vi_tri_audio_tu_thong_so(
        tg: f32,
        bpm_ht: f32,
        bpm_goc: f32,
        nhip_bd: f32,
        do_tre_ms: f32,
    ) -> f32 {
        let ti_le = if bpm_goc > 0.0 && bpm_ht > 0.0 {
            (bpm_ht / bpm_goc).clamp(0.25, 4.0)
        } else {
            1.0
        };
        let giay_bat_dau_goc = if bpm_goc > 0.0 {
            (nhip_bd * 60.0) / bpm_goc
        } else {
            0.0
        };
        let do_tre_giay = do_tre_ms / 1000.0;
        giay_bat_dau_goc + (tg - do_tre_giay) * ti_le
    }

    fn dong_bo_player_audio(
        player: &mut Option<Gd<AudioStreamPlayer2D>>,
        co_stream: bool,
        cho_phep_phat: bool,
        da_bat_dau: &mut bool,
        vi_tri: f32,
        dang_dung: bool,
        ti_le_toc_do: f32,
        doi_toc_do: bool,
    ) {
        let Some(p) = player.as_mut() else {
            return;
        };

        if doi_toc_do && co_stream {
            p.set_pitch_scale(ti_le_toc_do);
        }

        if vi_tri < 0.0 || !co_stream || !cho_phep_phat {
            if *da_bat_dau {
                *da_bat_dau = false;
                p.stop();
            }
            return;
        }

        let do_dai_stream = p.get_stream().map(|s| s.get_length() as f32).unwrap_or(0.0);
        if do_dai_stream > 0.0 && vi_tri >= do_dai_stream {
            if *da_bat_dau {
                *da_bat_dau = false;
                p.stop();
            }
            return;
        }

        if !*da_bat_dau {
            *da_bat_dau = true;
            p.play_ex().from_position(vi_tri).done();
            p.set_stream_paused(dang_dung);
            return;
        }

        if p.get_stream_paused() != dang_dung {
            p.set_stream_paused(dang_dung);
            if !dang_dung && p.is_playing() {
                let lech = (p.get_playback_position() - vi_tri).abs();
                if lech > NGUONG_LECH_AUDIO_GIAY {
                    p.seek(vi_tri);
                }
            }
        } else if !dang_dung && p.is_playing() {
            let lech = (p.get_playback_position() - vi_tri).abs();
            if lech > NGUONG_LECH_AUDIO_GIAY {
                p.seek(vi_tri);
            }
        }
    }

    #[func]
    pub fn bat_tat_phat_nhac(&mut self, bat: bool) {
        self.cho_phep_phat_nhac = bat;
        let (vi_tri, dang_dung) = if let Some(q) = self.quan_ly_sheet_node.as_ref() {
            let b = q.bind();
            (
                Self::tinh_vi_tri_audio_tu_thong_so(
                    b.get_thoi_gian(),
                    b.bpm,
                    b.get_bpm_goc(),
                    b.get_nhip_bat_dau_luyen_tap(),
                    b.get_do_tre_nhac_ms(),
                ),
                b.dang_bi_dung(),
            )
        } else {
            (-1.0, false)
        };

        if let Some(np) = self.nhac_player.as_mut() {
            if !bat {
                np.stop();
                self.da_bat_dau_nhac = false;
            } else if self.co_stream_nhac && vi_tri >= 0.0 {
                self.da_bat_dau_nhac = true;
                np.play_ex().from_position(vi_tri).done();
                np.set_stream_paused(dang_dung);
            }
        }
    }

    #[func]
    pub fn bat_tat_phat_loi(&mut self, bat: bool) {
        self.cho_phep_phat_loi = bat;
        let (vi_tri, dang_dung) = if let Some(q) = self.quan_ly_sheet_node.as_ref() {
            let b = q.bind();
            (
                Self::tinh_vi_tri_audio_tu_thong_so(
                    b.get_thoi_gian(),
                    b.bpm,
                    b.get_bpm_goc(),
                    b.get_nhip_bat_dau_luyen_tap(),
                    b.get_do_tre_loi_ms(),
                ),
                b.dang_bi_dung(),
            )
        } else {
            (-1.0, false)
        };

        if let Some(lp) = self.loi_player.as_mut() {
            if !bat {
                lp.stop();
                self.da_bat_dau_loi = false;
            } else if self.co_stream_loi && vi_tri >= 0.0 {
                self.da_bat_dau_loi = true;
                lp.play_ex().from_position(vi_tri).done();
                lp.set_stream_paused(dang_dung);
            }
        }
    }

    #[func]
    pub fn bat_tat_che_do_cho(&mut self, bat: bool) {
        if let Some(node) = self.quan_ly_sheet_node.as_mut() {
            node.bind_mut().set_cho_phep_cho(bat);
        }
    }

    pub fn set_thong_tin_bai_hat(&mut self) {
        let ten_bai_hat: Option<GString> = self.quan_ly_sheet_node.as_ref().map(|node| {
            let sheet_bind: GdRef<'_, QuanLySheet> = node.bind();
            sheet_bind.get_ten_bai_hat()
        });

        if let Some(ten_bai_hat) = ten_bai_hat {
            if let Some(mut label) = self.ten_bai_hat_label.clone() {
                label.set_text(&ten_bai_hat);
                self.hieu_ung_xuat_hien_label(&mut label);
            }
        }
    }

    pub fn hieu_ung_xuat_hien_label(&mut self, label: &mut Gd<Label>) {
        label.set_visible(true);
        let mut mau_goc: Color = label.get_modulate();
        mau_goc.a = 0.0;
        label.set_modulate(mau_goc);
        let mut mau_hien: Color = mau_goc;
        mau_hien.a = 1.0;

        let mut mau_an: Color = mau_goc;
        mau_an.a = 0.0;

        let doi_tuong: Gd<Object> = label.clone().upcast::<Object>();

        if let Some(mut tween) = self.base_mut().create_tween() {
            tween.tween_property(
                &doi_tuong,
                &NodePath::from("modulate"),
                &Variant::from(mau_hien),
                0.3,
            );
            tween.tween_interval(4.0);
            tween.tween_property(
                &doi_tuong,
                &NodePath::from("modulate"),
                &Variant::from(mau_an),
                0.5,
            );
        }
    }

    pub fn cat_nhat_diem_label(&mut self, diem_moi: i32) {
        self.diem = diem_moi;
        if let Some(label) = self.diem_label.as_mut() {
            let template: String = TranslationServer::singleton()
                .translate("CHOISHEET_SCORE_FORMAT")
                .to_string();
            label.set_text(&template.replace("%d", &self.diem.to_string()));
        }
    }

    fn xoa_to_mau_cac_phim_sai(&mut self) {
        let danh_sach: Vec<i32> = self.cac_phim_to_sai.drain().collect();
        for id_not in danh_sach {
            self.xu_ly_not_ra_area(id_not);
        }
    }

    fn hieu_ung_nhap_nhay_diem_sai(&mut self) {
        let Some(mut label) = self.diem_label.clone() else {
            return;
        };
        label.set_modulate(Color::from_rgba(1.3, 0.22, 0.22, 1.0));
        let doi_tuong: Gd<Object> = label.upcast::<Object>();
        if let Some(mut tween) = self.base_mut().create_tween() {
            tween.tween_property(
                &doi_tuong,
                &NodePath::from("modulate"),
                &Variant::from(Color::from_rgba(1.0, 1.0, 1.0, 1.0)),
                0.28,
            );
        }
    }

    fn xu_ly_bam_sai_phim(&mut self, so_phim: i32) {
        self.so_phim_sai += 1;
        self.diem = (self.diem - 25).max(0);
        self.cat_nhat_diem_label(self.diem);
        self.hieu_ung_nhap_nhay_diem_sai();

        if (0..=83).contains(&so_phim) {
            self.cac_phim_to_sai.insert(so_phim);
            if let Some(midi) = self.ban_phim_midi_node.as_mut() {
                midi.bind_mut().to_phim(so_phim, MAU_PHIM_SAI);
            }
        }

        let tong_sai: i32 = self.so_phim_sai;
        self.base_mut().emit_signal(
            "phim_bi_bam_sai",
            &[so_phim.to_variant(), tong_sai.to_variant()],
        );
    }

    #[func]
    pub fn kiem_tra_phim(&mut self, so_phim: i32) {
        let (ket_qua_bam, dang_choi_hop_le) = {
            let Some(qls) = self.quan_ly_sheet_node.as_mut() else {
                return;
            };
            let mut b = qls.bind_mut();
            let ket_qua = b.xu_ly_bam_phim_sheet(so_phim);
            let hop_le: bool = b.dang_choi_sheet()
                && (b.get_thoi_gian() >= 0.0 || b.co_not_trong_vung());
            (ket_qua, hop_le)
        };

        let Some((vi_tri_x, chieu_dai_duoi)) = ket_qua_bam else {
            if self.kiem_tra_bam_sai_phim && dang_choi_hop_le {
                self.xu_ly_bam_sai_phim(so_phim);
            }
            return;
        };

        self.cac_phim_to_sai.remove(&so_phim);
        self.xu_ly_not_ra_area(so_phim);

        if chieu_dai_duoi < 0.0 {
            let do_lech: f32 = (vi_tri_x - TOA_DO_X_DICH).abs();
            if do_lech <= 15.0 {
                self.diem += 100;
                self.so_phim_tot += 1;
            } else {
                self.diem += 50;
                self.so_phim_kha += 1;
            }
            self.cat_nhat_diem_label(self.diem);
        }
    }

    #[func]
    pub fn xu_ly_nha_phim(&mut self, so_phim: i32) {
        if self.cac_phim_to_sai.remove(&so_phim) {
            self.xu_ly_not_ra_area(so_phim);
        }

        let Some(qls) = self.quan_ly_sheet_node.as_mut() else {
            return;
        };

        let Some((vi_tri_x, chieu_dai_duoi)) = qls.bind_mut().xu_ly_nha_phim_sheet(so_phim) else {
            return;
        };

        if chieu_dai_duoi >= 0.0 {
            let toa_do_ket_thuc: f32 = vi_tri_x + chieu_dai_duoi;
            if toa_do_ket_thuc <= 150.0 {
                self.diem += 200;
                self.so_phim_tot += 1;
            } else if toa_do_ket_thuc <= 250.0 {
                self.diem += 50;
                self.so_phim_kha += 1;
            } else {
                self.so_phim_truot += 1;
            }
            self.cat_nhat_diem_label(self.diem);
        }
    }

    #[func]
    pub fn xu_ly_not_giu_hoan_thanh(&mut self) {
        self.diem += 200;
        self.so_phim_tot += 1;
        self.cat_nhat_diem_label(self.diem);
    }

    #[func]
    pub fn xu_ly_not_bi_truot(&mut self) {
        self.so_phim_truot += 1;
        self.cat_nhat_diem_label(self.diem);
    }

    #[func]
    pub fn reset_diem(&mut self) {
        self.diem = 0;
        self.so_phim_tot = 0;
        self.so_phim_kha = 0;
        self.so_phim_truot = 0;
        self.so_phim_sai = 0;
        self.xoa_to_mau_cac_phim_sai();
        if let Some(bt) = self.ban_tay_node.as_mut() {
            if self.phan_luyen_tap {
                bt.bind_mut().xoa_tat_ca_goi_y();
            } else {
                bt.bind_mut().bat_tat_ban_tay(false);
            }
        }
        self.da_bat_dau_nhac = false;
        self.da_bat_dau_loi = false;
        if let Some(np) = self.nhac_player.as_mut() {
            np.stop();
        }
        if let Some(lp) = self.loi_player.as_mut() {
            lp.stop();
        }
        self.cat_nhat_diem_label(self.diem);
    }

    pub fn lay_ten_che_do_luu(&self) -> &'static str {
        if self.phan_luyen_tap { "luyen_tap_sheet" } else { "choi_sheet" }
    }

    /// Công thức thống nhất giữa Rust (lưu lịch sử) và GDScript (màn hình tổng kết):
    #[func]
    pub fn lay_ti_le_hoan_thanh(&self) -> f32 {
        let tong_not = self
            .quan_ly_sheet_node
            .as_ref()
            .map(|q| q.bind().get_tong_so_not_sheet())
            .unwrap_or(0);
        let da_xu_ly: i32 = self.so_phim_tot + self.so_phim_kha + self.so_phim_truot;
        let phat_sai: i32 = if self.kiem_tra_bam_sai_phim { self.so_phim_sai } else { 0 };
        let mau_so: i32 = tong_not.max(da_xu_ly) + phat_sai;
        if mau_so <= 0 {
            return 0.0;
        }
        let diem_chinh_xac = (self.so_phim_tot as f32) + (self.so_phim_kha as f32) * 0.5;
        ((diem_chinh_xac / (mau_so as f32)) * 100.0).clamp(0.0, 100.0)
    }

    #[func]
    pub fn lay_hang_hien_tai(&self) -> GString {
        GString::from(DuLieuLichSu::tinh_hang(self.lay_ti_le_hoan_thanh()))
    }

    #[func]
    pub fn lay_diem_cao_nhat_cu(&self) -> i32 {
        self.diem_ky_luc
    }

    #[func]
    pub fn thoat_choi_thu(&mut self) {
        self.base_mut().queue_free();
    }

    #[func]
    pub fn tong_ket(&mut self) {
        self.base_mut().set_process(false);
        if let Some(np) = self.nhac_player.as_mut() {
            np.stop();
        }
        if let Some(lp) = self.loi_player.as_mut() {
            lp.stop();
        }
        self.cac_phim_to_sai.clear();
        if let Some(midi) = self.ban_phim_midi_node.as_mut() {
            midi.bind_mut().dung_to_tat_ca_phim();
        }
        if let Some(bt) = self.ban_tay_node.as_mut() {
            bt.bind_mut().xoa_tat_ca_goi_y();
        }

        if self.duong_dan_bai_hoc.is_empty() || self.che_do_choi_thu {
            return;
        }
        let ti_le: f32 = self.lay_ti_le_hoan_thanh();
        let hang: &str = DuLieuLichSu::tinh_hang(ti_le);
        let che_do: &str = self.lay_ten_che_do_luu();
        let path_str: String = self.duong_dan_bai_hoc.to_string();

        let mut ls: DuLieuLichSu = DuLieuLichSu::doc_lich_su();
        self.diem_ky_luc = ls
            .lay_ket_qua(che_do, &path_str)
            .map(|kq| kq.diem_cao_nhat)
            .unwrap_or(0);

        ls.cap_nhat_ket_qua(che_do, &path_str, self.diem, ti_le, hang);
    }

    fn lay_mau_to_phim(mau: &str) -> Color {
        match mau {
            "1" => Color::from_rgba(0.76, 0.28, 0.20, 0.90),
            "2" => Color::from_rgba(0.14, 0.68, 0.36, 0.88),
            "3" => Color::from_rgba(0.18, 0.52, 0.90, 0.88),
            "4" => Color::from_rgba(0.96, 0.78, 0.14, 0.90),
            "5" => Color::from_rgba(0.58, 0.28, 0.86, 0.88),
            _ => Color::from_rgba(0.24, 0.78, 0.94, 0.85),
        }
    }

    fn chuan_bi_danh_sach_ghi_chu(&mut self) {
        self.cac_ghi_chu_da_sap_xep.clear();
        for (khoa, noi_dung) in &self.cac_ghi_chu {
            if let Ok(nhip) = khoa.trim().parse::<f32>() {
                if nhip.is_finite() {
                    self.cac_ghi_chu_da_sap_xep.push((nhip, noi_dung.clone()));
                }
            }
        }
        self.cac_ghi_chu_da_sap_xep.sort_by(|a, b| {
            a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal)
        });
        self.chi_so_ghi_chu_hien_tai = None;
        self.da_xoa_ghi_chu = false;
    }

    fn cap_nhat_ghi_chu(&mut self, thoi_gian: f32, bpm: f32, nhip_bat_dau: f32) {
        if !self.phan_luyen_tap || self.cac_ghi_chu_da_sap_xep.is_empty() || thoi_gian < 0.0 || bpm <= 0.0 {
            if self.chi_so_ghi_chu_hien_tai.is_some() || !self.da_xoa_ghi_chu {
                self.chi_so_ghi_chu_hien_tai = None;
                self.da_xoa_ghi_chu = true;
                if let Some(label) = self.ghi_chu_label.as_mut() {
                    label.set_text("");
                }
            }
            return;
        }

        let nhip_hien_tai: f32 = nhip_bat_dau + thoi_gian * bpm / 60.0;
        let pos: usize = self
            .cac_ghi_chu_da_sap_xep
            .partition_point(|(nhip, _)| *nhip <= nhip_hien_tai);
        let chi_so_moi = pos.checked_sub(1);

        if chi_so_moi != self.chi_so_ghi_chu_hien_tai {
            self.chi_so_ghi_chu_hien_tai = chi_so_moi;
            self.da_xoa_ghi_chu = chi_so_moi.is_none();
            if let Some(label) = self.ghi_chu_label.as_mut() {
                if let Some(idx) = chi_so_moi {
                    label.set_text(&self.cac_ghi_chu_da_sap_xep[idx].1);
                } else {
                    label.set_text("");
                }
            }
        }
    }

    #[func]
    pub fn bat_tat_to_mau_phim(&mut self, bat: bool) {
        let cho_phep: bool = bat && self.phan_luyen_tap;
        if let Some(qls) = self.quan_ly_sheet_node.as_mut() {
            qls.bind_mut().bat_tat_to_mau_phim(cho_phep);
        }

        if let Some(midi) = self.ban_phim_midi_node.as_mut() {
            if !cho_phep {
                midi.bind_mut().dung_to_tat_ca_phim();
            } else if let Some(qls) = self.quan_ly_sheet_node.as_ref() {
                let ds = qls.bind().lay_cac_not_to_mau_trong_vung();
                let mut midi_bind = midi.bind_mut();
                for (id_not, mau_not) in ds {
                    midi_bind.to_phim(id_not, Self::lay_mau_to_phim(&mau_not));
                }
            }
        }
    }

    #[func]
    pub fn bat_tat_huong_dan_dat_tay(&mut self, bat: bool) {
        // Bắt buộc TẮT hoàn toàn trong chế độ Chơi Sheet hoàn chỉnh (!phan_luyen_tap)
        let cho_phep: bool = bat && self.phan_luyen_tap;
        if let Some(qls) = self.quan_ly_sheet_node.as_mut() {
            qls.bind_mut().bat_tat_ban_tay(cho_phep);
        }
        if let Some(mut chk) = self.base().try_get_node_as::<CheckButton>("NutMenu/Menu/huong_dan_dat_tay") {
            chk.set_pressed_no_signal(cho_phep);
        }
        if let Some(mut chk_midi) = self.base().try_get_node_as::<CheckButton>("MIDI/PanelCaiDatDan/VBox/CheckHienBanTay") {
            chk_midi.set_pressed_no_signal(cho_phep);
        }
        if let Some(bt) = self.ban_tay_node.as_mut() {
            bt.bind_mut().bat_tat_ban_tay(cho_phep);
            if cho_phep {
                if let Some(qls) = self.quan_ly_sheet_node.as_ref() {
                    let (ds_k1, ds_k2) = qls.bind().lay_cac_not_theo_khuong_trong_vung();
                    let mut bt_bind = bt.bind_mut();
                    for (id_not, mau_not) in ds_k1 {
                        bt_bind.xu_ly_not_vao_k1(id_not, GString::from(&mau_not));
                    }
                    for (id_not, mau_not) in ds_k2 {
                        bt_bind.xu_ly_not_vao_k2(id_not, GString::from(&mau_not));
                    }
                }
            }
        }
    }

    #[func]
    pub fn xu_ly_not_vao_area(&mut self, id_not: i32, mau_not: GString) {
        let cho_phep = self
            .quan_ly_sheet_node
            .as_ref()
            .map(|q| q.bind().get_cho_phep_to_mau_phim())
            .unwrap_or(false);
        if !cho_phep || id_not == 100 {
            return;
        }
        if let Some(midi) = self.ban_phim_midi_node.as_mut() {
            let mau = Self::lay_mau_to_phim(&mau_not.to_string());
            midi.bind_mut().to_phim(id_not, mau);
        }
    }

    #[func]
    pub fn xu_ly_not_ra_area(&mut self, id_not: i32) {
        if id_not == 100 {
            return;
        }
        let (cho_phep, mau_con_lai) = if let Some(qls) = self.quan_ly_sheet_node.as_ref() {
            let b = qls.bind();
            let cho_phep = b.get_cho_phep_to_mau_phim();
            let mau = if cho_phep {
                b.tim_mau_not_con_lai_trong_vung(id_not)
            } else {
                None
            };
            (cho_phep, mau)
        } else {
            (false, None)
        };

        if let Some(midi) = self.ban_phim_midi_node.as_mut() {
            if let (true, Some(mau)) = (cho_phep, mau_con_lai) {
                midi.bind_mut().to_phim(id_not, Self::lay_mau_to_phim(&mau));
            } else {
                midi.bind_mut().dung_to_phim(id_not);
            }
        }
    }
}

#[godot_api]
impl IControl for ChoiSheet {
    fn ready(&mut self) {
        self.ban_phim_midi_node = self.base().try_get_node_as::<BanPhimMidi>("MIDI/BanPhimPiano");
        self.ban_tay_node = self.base().try_get_node_as::<BanTay>("BanTay");
        self.quan_ly_sheet_node = self.base().try_get_node_as::<QuanLySheet>("QuanLySheet");
        self.nhac_player = self.base().try_get_node_as::<AudioStreamPlayer2D>("nhac");
        self.loi_player = self.base().try_get_node_as::<AudioStreamPlayer2D>("loi");
        self.diem_label = self.base().try_get_node_as::<Label>("diem");
        self.ghi_chu_label = self.base().try_get_node_as::<Label>("ghi_chu");
        self.cho_phep_phat_nhac = true;
        self.cho_phep_phat_loi = true;
        self.ti_le_toc_do_audio_cu = 1.0;

        if let Some(qls) = self.quan_ly_sheet_node.as_mut() {
            qls.bind_mut().bat_tat_cho_phep_xoa_not(true);
        }

        let check_phim_midi: Callable = self.base().callable("kiem_tra_phim");
        let nha_phim_midi: Callable = self.base().callable("xu_ly_nha_phim");

        if let Some(mut midi_node) = self.ban_phim_midi_node.clone() {
            midi_node.connect("phim_vua_duoc_bam", &check_phim_midi);
            midi_node.connect("phim_vua_duoc_nha", &nha_phim_midi);
        }

        let callable_truot = self.base().callable("xu_ly_not_bi_truot");
        let callable_giu_xong = self.base().callable("xu_ly_not_giu_hoan_thanh");
        let callable_vao = self.base().callable("xu_ly_not_vao_area");
        let callable_ra = self.base().callable("xu_ly_not_ra_area");

        let khuong_1 = self.base().try_get_node_as::<KhuongNhac>("QuanLySheet/K1");
        let khuong_2 = self.base().try_get_node_as::<KhuongNhac>("QuanLySheet/K2");

        if let Some(mut k1) = khuong_1 {
            k1.connect("not_bi_truot", &callable_truot);
            k1.connect("not_giu_hoan_thanh", &callable_giu_xong);
            k1.connect("not_vao_area", &callable_vao);
            k1.connect("not_ra_area", &callable_ra);
        }
        if let Some(mut k2) = khuong_2 {
            k2.connect("not_bi_truot", &callable_truot);
            k2.connect("not_giu_hoan_thanh", &callable_giu_xong);
            k2.connect("not_vao_area", &callable_vao);
            k2.connect("not_ra_area", &callable_ra);
        }

        // Kết nối các nút bật/tắt
        let call_to_phim = self.base().callable("bat_tat_to_mau_phim");
        if let Some(mut chk) = self.base().try_get_node_as::<CheckButton>("NutMenu/Menu/to_mau_phim") {
            if !chk.is_connected("toggled", &call_to_phim) {
                chk.connect("toggled", &call_to_phim);
            }
        }
        let call_dat_tay = self.base().callable("bat_tat_huong_dan_dat_tay");
        if let Some(mut chk) = self.base().try_get_node_as::<CheckButton>("NutMenu/Menu/huong_dan_dat_tay") {
            if !chk.is_connected("toggled", &call_dat_tay) {
                chk.connect("toggled", &call_dat_tay);
            }
        }
        let call_nhac = self.base().callable("bat_tat_phat_nhac");
        if let Some(mut chk) = self.base().try_get_node_as::<CheckButton>("NutMenu/Menu/bat_tat_nhac") {
            if !chk.is_connected("toggled", &call_nhac) {
                chk.connect("toggled", &call_nhac);
            }
        }
        let call_loi: Callable = self.base().callable("bat_tat_phat_loi");
        if let Some(mut chk) = self.base().try_get_node_as::<CheckButton>("NutMenu/Menu/bat_tat_loi") {
            if !chk.is_connected("toggled", &call_loi) {
                chk.connect("toggled", &call_loi);
            }
        }

        let duong_dan: GString = self.duong_dan_bai_hoc.clone();
        if !duong_dan.is_empty() {
            if self.phan_luyen_tap {
                if let Some(du_lieu_lt) = doc_sheet_json::doc_file_luyen_tap(&duong_dan.to_string()) {
                    self.cho_phep_phat_nhac = du_lieu_lt.phat_nhac;
                    self.cho_phep_phat_loi = du_lieu_lt.phat_loi;
                    self.cac_ghi_chu = du_lieu_lt.cac_ghi_chu;
                    self.chuan_bi_danh_sach_ghi_chu();

                    if let Some(quan_ly_sheet) = self.quan_ly_sheet_node.as_mut() {
                        let mut qls_bind = quan_ly_sheet.bind_mut();
                        qls_bind.set_che_do_luyen_tap(true);
                        qls_bind.set_cho_phep_cho(du_lieu_lt.cho_phep_cho);
                        qls_bind.bat_tat_am_thanh_nhip(du_lieu_lt.cho_phep_am_thanh_nhip);
                        qls_bind.bat_tat_hien_thi_ten_khac(du_lieu_lt.hien_thi_ten_khac);
                        qls_bind.bat_tat_to_mau_phim(du_lieu_lt.to_mau_phim);
                        qls_bind.bat_tat_ban_tay(du_lieu_lt.hien_thi_ban_tay);

                        qls_bind.khoi_tao_sheet(
                            du_lieu_lt.duong_dan_sheet.into(),
                            du_lieu_lt.khuong.into(),
                            du_lieu_lt.phan_thoi_gian.into(),
                        );
                        if let Some(bpm_moi) = du_lieu_lt.bpm_tuy_chinh {
                            if bpm_moi > 0.0 {
                                qls_bind.bpm = bpm_moi;
                            }
                        }
                    }

                    if let Some(mut chk) = self.base().try_get_node_as::<CheckButton>("NutMenu/Menu/bat_tat_nhip") {
                        chk.set_pressed_no_signal(du_lieu_lt.cho_phep_am_thanh_nhip);
                    }
                    if let Some(mut chk) = self.base().try_get_node_as::<CheckButton>("NutMenu/Menu/che_do_cho") {
                        chk.set_pressed_no_signal(du_lieu_lt.cho_phep_cho);
                    }
                    if let Some(mut chk) = self.base().try_get_node_as::<CheckButton>("NutMenu/Menu/hien_ten_khac") {
                        chk.set_pressed_no_signal(du_lieu_lt.hien_thi_ten_khac);
                    }
                    if let Some(mut chk) = self.base().try_get_node_as::<CheckButton>("NutMenu/Menu/to_mau_phim") {
                        chk.set_pressed_no_signal(du_lieu_lt.to_mau_phim);
                    }
                    if let Some(mut chk) = self.base().try_get_node_as::<CheckButton>("NutMenu/Menu/huong_dan_dat_tay") {
                        chk.set_pressed_no_signal(du_lieu_lt.hien_thi_ban_tay);
                    }
                    if let Some(mut chk_midi) = self.base().try_get_node_as::<CheckButton>("MIDI/PanelCaiDatDan/VBox/CheckHienBanTay") {
                        chk_midi.set_pressed_no_signal(du_lieu_lt.hien_thi_ban_tay);
                    }
                    if let Some(bt) = self.ban_tay_node.as_mut() {
                        bt.bind_mut().bat_tat_ban_tay(du_lieu_lt.hien_thi_ban_tay);
                    }
                    if let Some(mut chk) = self.base().try_get_node_as::<CheckButton>("NutMenu/Menu/bat_tat_nhac") {
                        chk.set_pressed_no_signal(du_lieu_lt.phat_nhac);
                    }
                    if let Some(mut chk) = self.base().try_get_node_as::<CheckButton>("NutMenu/Menu/bat_tat_loi") {
                        chk.set_pressed_no_signal(du_lieu_lt.phat_loi);
                    }

                    self.thiet_lap_am_thanh_bai_hat();
                    self.set_thong_tin_bai_hat();

                    if let Some(label) = self.ten_bai_hat_label.as_mut() {
                        label.set_text(&du_lieu_lt.ten_bai_hoc);
                    }
                }
            } else {
                self.cho_phep_phat_nhac = true;
                self.cho_phep_phat_loi = true;
                if let Some(quan_ly_sheet) = self.quan_ly_sheet_node.as_mut() {
                    let mut qls_bind = quan_ly_sheet.bind_mut();
                    qls_bind.set_che_do_luyen_tap(false);
                    qls_bind.bat_tat_ban_tay(false);
                    qls_bind.khoi_tao_sheet(duong_dan, "".into(), "".into());
                }
                if let Some(bt) = self.ban_tay_node.as_mut() {
                    bt.bind_mut().bat_tat_ban_tay(false);
                }
                if let Some(mut chk) = self.base().try_get_node_as::<CheckButton>("NutMenu/Menu/huong_dan_dat_tay") {
                    chk.set_pressed_no_signal(false);
                    chk.set_visible(false);
                }
                if let Some(mut chk_midi) = self.base().try_get_node_as::<CheckButton>("MIDI/PanelCaiDatDan/VBox/CheckHienBanTay") {
                    chk_midi.set_pressed_no_signal(false);
                    chk_midi.set_visible(false);
                }
                self.thiet_lap_am_thanh_bai_hat();
                self.set_thong_tin_bai_hat();
            }
        }

        if let Some(mut btn_thoat) = self.base().try_get_node_as::<Button>("thoat_choi_thu") {
            btn_thoat.set_visible(self.che_do_choi_thu);
            let callable_thoat: Callable = self.base().callable("thoat_choi_thu");
            if !btn_thoat.is_connected("button_down", &callable_thoat) {
                btn_thoat.connect("button_down", &callable_thoat);
            }
        }
    }

    fn process(&mut self, _delta: f64) {
        let Some(qls) = self.quan_ly_sheet_node.as_ref() else {
            return;
        };

        // Chỉ bind() QuanLySheet ĐÚNG 1 LẦN mỗi frame
        let (tg, dang_dung, tre_nhac_ms, tre_loi_ms, bpm, bpm_goc, nhip_bat_dau) = {
            let b = qls.bind();
            (
                b.get_thoi_gian(),
                b.dang_bi_dung(),
                b.get_do_tre_nhac_ms(),
                b.get_do_tre_loi_ms(),
                b.bpm,
                b.get_bpm_goc(),
                b.get_nhip_bat_dau_luyen_tap(),
            )
        };

        self.cap_nhat_ghi_chu(tg, bpm, nhip_bat_dau);

        if tg < 0.0 {
            if self.da_bat_dau_nhac {
                self.da_bat_dau_nhac = false;
                if let Some(np) = self.nhac_player.as_mut() {
                    np.stop();
                }
            }
            if self.da_bat_dau_loi {
                self.da_bat_dau_loi = false;
                if let Some(lp) = self.loi_player.as_mut() {
                    lp.stop();
                }
            }
            return;
        }

        let ti_le_toc_do = if bpm_goc > 0.0 && bpm > 0.0 {
            (bpm / bpm_goc).clamp(0.25, 4.0)
        } else {
            1.0
        };
        let doi_toc_do = (ti_le_toc_do - self.ti_le_toc_do_audio_cu).abs() > 0.001;
        if doi_toc_do {
            self.ti_le_toc_do_audio_cu = ti_le_toc_do;
        }

        let vi_tri_nhac = Self::tinh_vi_tri_audio_tu_thong_so(tg, bpm, bpm_goc, nhip_bat_dau, tre_nhac_ms);
        let vi_tri_loi = Self::tinh_vi_tri_audio_tu_thong_so(tg, bpm, bpm_goc, nhip_bat_dau, tre_loi_ms);

        Self::dong_bo_player_audio(
            &mut self.nhac_player,
            self.co_stream_nhac,
            self.cho_phep_phat_nhac,
            &mut self.da_bat_dau_nhac,
            vi_tri_nhac,
            dang_dung,
            ti_le_toc_do,
            doi_toc_do,
        );

        Self::dong_bo_player_audio(
            &mut self.loi_player,
            self.co_stream_loi,
            self.cho_phep_phat_loi,
            &mut self.da_bat_dau_loi,
            vi_tri_loi,
            dang_dung,
            ti_le_toc_do,
            doi_toc_do,
        );
    }
}

use std::collections::HashMap;
use godot::classes::FileAccess;
use godot::global::godot_print;
use midly::{MetaMessage, MidiMessage, Smf, Timing, TrackEventKind};

use crate::check_ten_not::{co_thang_giang, id_sang_hang_phim_trang};
use crate::doc_sheet_json::{dua_ve_phim_trang, tien_xu_ly_khuong, NotNhacJson};

const MAC_DINH_US_MOI_NHIP: f64 = 500_000.0; // 120 BPM

#[derive(Clone, Debug)]
struct SuKienTempo {
    tick: u64,
    us_moi_nhip: f64,
}

#[derive(Clone, Debug)]
struct SuKienHoaBieu {
    tick: u64,
    so_dau: i8, // > 0: số dấu thăng (#), < 0: số dấu giáng (b)
}

#[derive(Clone, Debug)]
struct NotThoMidi {
    id_not: i32,
    tick_bat_dau: u64,
    tick_ket_thuc: u64,
}

#[derive(Clone, Debug)]
struct ThongTinTrack {
    ten_track: String,
    co_nhac_cu_piano: bool,
    cac_not: Vec<NotThoMidi>,
}

/// Bảng quy đổi thời gian theo toàn bộ danh sách MetaMessage::Tempo trong file MIDI
struct BanDoTempo {
    cac_doan: Vec<(u64, f64, f64)>, // (tick_bat_dau, giay_bat_dau, us_moi_nhip)
    ticks_per_beat: f64,
    smpte_ticks_per_sec: Option<f64>,
}

impl BanDoTempo {
    fn tu_su_kien(timing: Timing, su_kien_goc: Vec<SuKienTempo>) -> Option<Self> {
        let (ticks_per_beat, smpte_ticks_per_sec) = match timing {
            Timing::Metrical(t) => {
                let tpq = t.as_int() as f64;
                if tpq <= 0.0 {
                    return None;
                }
                (tpq, None)
            }
            Timing::Timecode(fps, sub) => {
                let tps = (fps.as_f32() as f64) * (sub as f64);
                if tps <= 0.0 {
                    return None;
                }
                (1.0, Some(tps))
            }
        };

        let mut ds = su_kien_goc;
        ds.sort_by_key(|e| e.tick);

        // Nếu có nhiều sự kiện Tempo tại cùng 1 tick, chỉ giữ sự kiện cuối cùng theo chuẩn MIDI
        let mut da_gop: Vec<SuKienTempo> = Vec::with_capacity(ds.len() + 1);
        for sk in ds {
            if sk.us_moi_nhip <= 0.0 {
                continue;
            }
            if let Some(cuoi) = da_gop.last_mut() {
                if cuoi.tick == sk.tick {
                    cuoi.us_moi_nhip = sk.us_moi_nhip;
                    continue;
                }
            }
            da_gop.push(sk);
        }

        if da_gop.is_empty() || da_gop[0].tick > 0 {
            da_gop.insert(
                0,
                SuKienTempo {
                    tick: 0,
                    us_moi_nhip: MAC_DINH_US_MOI_NHIP,
                },
            );
        }

        let mut cac_doan: Vec<(u64, f64, f64)> = Vec::with_capacity(da_gop.len());
        let mut giay_tich_luy = 0.0_f64;
        for (idx, sk) in da_gop.iter().enumerate() {
            if idx > 0 {
                let (tick_truoc, _, us_truoc) = cac_doan[idx - 1];
                let delta_tick = sk.tick.saturating_sub(tick_truoc) as f64;
                giay_tich_luy += (delta_tick / ticks_per_beat) * (us_truoc / 1_000_000.0);
            }
            cac_doan.push((sk.tick, giay_tich_luy, sk.us_moi_nhip));
        }

        Some(Self {
            cac_doan,
            ticks_per_beat,
            smpte_ticks_per_sec,
        })
    }

    fn tick_sang_giay(&self, tick: u64) -> f64 {
        if let Some(tps) = self.smpte_ticks_per_sec {
            return (tick as f64) / tps;
        }
        let pos = self.cac_doan.partition_point(|(t, _, _)| *t <= tick);
        let idx = pos.saturating_sub(1);
        let (tick_bd, giay_bd, us_moi_nhip) = self.cac_doan[idx];
        let delta_tick = tick.saturating_sub(tick_bd) as f64;
        giay_bd + (delta_tick / self.ticks_per_beat) * (us_moi_nhip / 1_000_000.0)
    }

    /// Chọn BPM chủ đạo (chiếm tổng thời lượng dài nhất của bản nhạc) thay vì bị ghi đè bởi đoạn chậm dần cuối bài
    fn bpm_chu_dao(&self, tick_cuoi_bai: u64) -> f32 {
        if self.smpte_ticks_per_sec.is_some() {
            return 120.0;
        }
        if self.cac_doan.len() == 1 || tick_cuoi_bai == 0 {
            let bpm = 60_000_000.0 / self.cac_doan[0].2;
            return (bpm as f32).clamp(20.0, 300.0).round();
        }

        let mut thoi_luong_theo_bpm: HashMap<i32, f64> = HashMap::new();
        for i in 0..self.cac_doan.len() {
            let (t_bd, g_bd, us) = self.cac_doan[i];
            if t_bd >= tick_cuoi_bai {
                break;
            }
            let g_kt = if i + 1 < self.cac_doan.len() && self.cac_doan[i + 1].0 < tick_cuoi_bai {
                self.cac_doan[i + 1].1
            } else {
                self.tick_sang_giay(tick_cuoi_bai)
            };
            let thoi_luong = (g_kt - g_bd).max(0.0);
            let bpm_int = ((60_000_000.0 / us) as f32).clamp(20.0, 300.0).round() as i32;
            *thoi_luong_theo_bpm.entry(bpm_int).or_insert(0.0) += thoi_luong;
        }

        thoi_luong_theo_bpm
            .into_iter()
            .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
            .map(|(bpm, _)| bpm as f32)
            .unwrap_or(120.0)
    }
}

pub struct MIDIRead {
    pub file_midi: String,
    pub ten_bai_hat: String,
    pub ten_tac_gia: String,
    pub ten_nguoi_tao: String,
    pub loai_vach_nhip: String,
    pub bpm: f32,
    pub khuong_1: Vec<NotNhacJson>,
    pub khuong_2: Vec<NotNhacJson>,
    pub mien_bat_dau_k1: i32,
    pub mien_bat_dau_k2: i32,
}

impl MIDIRead {
    pub fn new(
        file_midi: &str,
        ten_bai_hat: &str,
        ten_tac_gia: &str,
        ten_nguoi_tao: &str,
    ) -> Self {
        Self {
            file_midi: file_midi.to_string(),
            ten_bai_hat: ten_bai_hat.to_string(),
            ten_tac_gia: ten_tac_gia.to_string(),
            ten_nguoi_tao: ten_nguoi_tao.to_string(),
            loai_vach_nhip: String::from("4/4"),
            bpm: 120.0,
            khuong_1: Vec::new(),
            khuong_2: Vec::new(),
            mien_bat_dau_k1: 36,
            mien_bat_dau_k2: 24,
        }
    }

    pub fn khoi_tao(&mut self) -> bool {
        let mut bytes: Vec<u8> = FileAccess::get_file_as_bytes(&self.file_midi).to_vec();
        if bytes.is_empty() {
            if let Ok(fs_bytes) = std::fs::read(&self.file_midi) {
                bytes = fs_bytes;
            }
        }

        if bytes.is_empty() {
            godot_print!("Lỗi MIDIRead: Không thể đọc hoặc file rỗng: {}", self.file_midi);
            return false;
        }

        self.khoi_tao_tu_bytes(&bytes)
    }

    /// Phân tích trực tiếp dữ liệu nhị phân của tệp MIDI (tách khỏi Godot FileAccess để dễ kiểm thử)
    pub fn khoi_tao_tu_bytes(&mut self, bytes: &[u8]) -> bool {
        self.khuong_1.clear();
        self.khuong_2.clear();
        self.loai_vach_nhip = String::from("4/4");
        self.bpm = 120.0;

        let smf = match Smf::parse(bytes) {
            Ok(s) => s,
            Err(loi) => {
                godot_print!("Lỗi phân tích cấu trúc MIDI: {}", loi);
                return false;
            }
        };

        let mut su_kien_tempo: Vec<SuKienTempo> = Vec::new();
        let mut su_kien_hoa_bieu: Vec<SuKienHoaBieu> = Vec::new();
        let mut da_co_vach_nhip = false;
        let mut tick_cuoi_cung: u64 = 0;
        let mut cac_track_co_not: Vec<ThongTinTrack> = Vec::new();

        for (track_idx, track) in smf.tracks.iter().enumerate() {
            let mut tick_hien_tai: u64 = 0;
            // Lưu nốt đang giữ theo khóa (channel, midi_key) để tránh va chạm giữa các kênh
            let mut phim_dang_giu: HashMap<(u8, u8), u64> = HashMap::new();
            let mut nhac_cu_theo_kenh: HashMap<u8, u8> = HashMap::new();
            let mut ten_track = String::new();
            let mut ds_not_tho: Vec<NotThoMidi> = Vec::new();
            let mut so_not_piano: usize = 0;

            for event in track {
                tick_hien_tai = tick_hien_tai.saturating_add(event.delta.as_int() as u64);

                match event.kind {
                    TrackEventKind::Meta(meta) => match meta {
                        MetaMessage::Tempo(micro_giay_moi_nhip) => {
                            let us = micro_giay_moi_nhip.as_int() as f64;
                            if us > 0.0 {
                                su_kien_tempo.push(SuKienTempo {
                                    tick: tick_hien_tai,
                                    us_moi_nhip: us,
                                });
                            }
                        }
                        MetaMessage::TimeSignature(tu_so, mau_so_luy_thua, _, _) => {
                            if !da_co_vach_nhip {
                                if let Some(mau_so) = 1_u32.checked_shl(mau_so_luy_thua as u32) {
                                    let chuoi_nhip = format!("{}/{}", tu_so, mau_so);
                                    if matches!(
                                        chuoi_nhip.as_str(),
                                        "4/4" | "3/4" | "3/8" | "2/4" | "6/8"
                                    ) {
                                        self.loai_vach_nhip = chuoi_nhip;
                                        da_co_vach_nhip = true;
                                    }
                                }
                            }
                        }
                        MetaMessage::KeySignature(so_dau, _) => {
                            su_kien_hoa_bieu.push(SuKienHoaBieu {
                                tick: tick_hien_tai,
                                so_dau,
                            });
                        }
                        MetaMessage::TrackName(raw) => {
                            let sach = Self::doc_chuoi_an_toan(raw);
                            if !sach.is_empty() {
                                if ten_track.is_empty() {
                                    ten_track = sach.clone();
                                }
                                if track_idx == 0 && self.ten_bai_hat.is_empty() {
                                    self.ten_bai_hat = sach;
                                }
                            }
                        }
                        MetaMessage::Copyright(raw) => {
                            if self.ten_nguoi_tao.is_empty() {
                                let sach = Self::doc_chuoi_an_toan(raw);
                                if !sach.is_empty() {
                                    self.ten_nguoi_tao = sach;
                                }
                            }
                        }
                        MetaMessage::Text(raw) => {
                            if self.ten_tac_gia.is_empty() {
                                let sach = Self::doc_chuoi_an_toan(raw);
                                if !sach.is_empty() {
                                    self.ten_tac_gia = sach;
                                }
                            }
                        }
                        _ => {}
                    },
                    TrackEventKind::Midi { channel, message } => {
                        let ch = channel.as_int();
                        // Bỏ qua kênh 10 (ch == 9) vì đây là kênh trống/bộ gõ theo chuẩn General MIDI
                        if ch == 9 {
                            continue;
                        }

                        match message {
                            MidiMessage::ProgramChange { program } => {
                                nhac_cu_theo_kenh.insert(ch, program.as_int());
                            }
                            MidiMessage::NoteOn { key, vel } => {
                                let k = key.as_int();
                                let khoa = (ch, k);
                                if vel.as_int() > 0 {
                                    // Nếu phím này đang giữ (đánh nối legato) -> chốt nốt cũ trước khi mở nốt mới
                                    if let Some(tick_bd_cu) = phim_dang_giu.insert(khoa, tick_hien_tai)
                                    {
                                        if let Some(id_not) = Self::chuyen_midi_key_sang_id_84(k) {
                                            ds_not_tho.push(NotThoMidi {
                                                id_not,
                                                tick_bat_dau: tick_bd_cu,
                                                tick_ket_thuc: tick_hien_tai.max(tick_bd_cu),
                                            });
                                            tick_cuoi_cung = tick_cuoi_cung.max(tick_hien_tai);
                                        }
                                    }
                                    let prog = nhac_cu_theo_kenh.get(&ch).copied().unwrap_or(0);
                                    if prog <= 7 {
                                        so_not_piano += 1;
                                    }
                                } else if let Some(tick_bd) = phim_dang_giu.remove(&khoa) {
                                    if let Some(id_not) = Self::chuyen_midi_key_sang_id_84(k) {
                                        ds_not_tho.push(NotThoMidi {
                                            id_not,
                                            tick_bat_dau: tick_bd,
                                            tick_ket_thuc: tick_hien_tai.max(tick_bd),
                                        });
                                        tick_cuoi_cung = tick_cuoi_cung.max(tick_hien_tai);
                                    }
                                }
                            }
                            MidiMessage::NoteOff { key, .. } => {
                                let k = key.as_int();
                                if let Some(tick_bd) = phim_dang_giu.remove(&(ch, k)) {
                                    if let Some(id_not) = Self::chuyen_midi_key_sang_id_84(k) {
                                        ds_not_tho.push(NotThoMidi {
                                            id_not,
                                            tick_bat_dau: tick_bd,
                                            tick_ket_thuc: tick_hien_tai.max(tick_bd),
                                        });
                                        tick_cuoi_cung = tick_cuoi_cung.max(tick_hien_tai);
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                    _ => {}
                }
            }

            // Chốt các nốt chưa có NoteOff trước khi kết thúc track để tránh rơi nốt cuối bài
            for ((_, k), tick_bd) in phim_dang_giu.drain() {
                if let Some(id_not) = Self::chuyen_midi_key_sang_id_84(k) {
                    let tick_kt = tick_hien_tai.max(tick_bd);
                    ds_not_tho.push(NotThoMidi {
                        id_not,
                        tick_bat_dau: tick_bd,
                        tick_ket_thuc: tick_kt,
                    });
                    tick_cuoi_cung = tick_cuoi_cung.max(tick_kt);
                }
            }

            if !ds_not_tho.is_empty() {
                let ten_lower = ten_track.to_lowercase();
                let co_ten_piano = ten_lower.contains("piano")
                    || ten_lower.contains("right")
                    || ten_lower.contains("left")
                    || ten_lower.contains("treble")
                    || ten_lower.contains("bass")
                    || ten_lower.contains("tay phai")
                    || ten_lower.contains("tay trai");
                let co_nhac_cu_piano = co_ten_piano || so_not_piano * 2 >= ds_not_tho.len();

                cac_track_co_not.push(ThongTinTrack {
                    ten_track,
                    co_nhac_cu_piano,
                    cac_not: ds_not_tho,
                });
            }
        }

        if cac_track_co_not.is_empty() {
            godot_print!("Cảnh báo: File MIDI không chứa nốt nhạc piano hợp lệ nào!");
            return false;
        }

        let Some(ban_do_tempo) = BanDoTempo::tu_su_kien(smf.header.timing, su_kien_tempo) else {
            godot_print!("Lỗi MIDIRead: Header timing không hợp lệ!");
            return false;
        };

        self.bpm = ban_do_tempo.bpm_chu_dao(tick_cuoi_cung);

        su_kien_hoa_bieu.sort_by_key(|h| h.tick);

        if self.ten_bai_hat.is_empty() {
            if let Some(ten_file) = std::path::Path::new(&self.file_midi)
                .file_stem()
                .and_then(|s| s.to_str())
            {
                self.ten_bai_hat = ten_file.to_string();
            }
        }

        // Quy đổi các nốt thô sang NotNhacJson dựa trên bản đồ thời gian thực & hóa biểu
        let mut cac_track_not_json: Vec<(String, bool, Vec<NotNhacJson>)> = cac_track_co_not
            .into_iter()
            .map(|t| {
                let ds = t
                    .cac_not
                    .into_iter()
                    .map(|n| {
                        Self::chuyen_not_tho_sang_json(
                            n,
                            &ban_do_tempo,
                            self.bpm,
                            &su_kien_hoa_bieu,
                        )
                    })
                    .collect();
                (t.ten_track, t.co_nhac_cu_piano, ds)
            })
            .collect();

        // Tách thông minh ra 2 khuông Tay phải (K1) và Tay trái (K2)
        let (mut ds_tho_k1, mut ds_tho_k2) = Self::tach_hai_khuong(&mut cac_track_not_json);

        // Làm sạch trùng lặp & chống chồng lấn đuôi nốt cùng cao độ (KHÔNG bóp méo quãng tám của bài nhạc)
        Self::lam_sach_va_chong_chong_lan(&mut ds_tho_k1);
        Self::lam_sach_va_chong_chong_lan(&mut ds_tho_k2);

        // Tự động gán màu ngón tay chuẩn piano 1-5 đối xứng hai tay
        Self::gan_mau_ngon_tay_tu_dong(&mut ds_tho_k1, true);
        Self::gan_mau_ngon_tay_tu_dong(&mut ds_tho_k2, false);

        let mien_goi_y_k1 = Self::tim_mien_khoi_dau(&ds_tho_k1, 36);
        let mien_goi_y_k2 = Self::tim_mien_khoi_dau(&ds_tho_k2, 24);

        let (mien_k1_chuan, k1_da_xu_ly) =
            tien_xu_ly_khuong(ds_tho_k1, mien_goi_y_k1, false, 0.0, f32::MAX);
        let (mien_k2_chuan, k2_da_xu_ly) =
            tien_xu_ly_khuong(ds_tho_k2, mien_goi_y_k2, false, 0.0, f32::MAX);

        self.mien_bat_dau_k1 = mien_k1_chuan;
        self.mien_bat_dau_k2 = mien_k2_chuan;
        self.khuong_1 = k1_da_xu_ly;
        self.khuong_2 = k2_da_xu_ly;

        true
    }

    fn doc_chuoi_an_toan(raw: &[u8]) -> String {
        String::from_utf8_lossy(raw)
            .chars()
            .filter(|c| !c.is_control())
            .collect::<String>()
            .trim()
            .to_string()
    }

    /// Chuyển MIDI key (0..127) sang ID bàn phím 84 phím (0..=83, tức C1..B7).
    /// Với 4 phím rìa của đàn 88 phím (A0..B0 và C8), dịch ±1 quãng tám để giữ đủ nốt trầm/cao thay vì bỏ mất.
    fn chuyen_midi_key_sang_id_84(midi_key: u8) -> Option<i32> {
        let mut id = (midi_key as i32) - 24;
        if (-3..0).contains(&id) {
            id += 12;
        } else if id == 84 {
            id -= 12;
        }
        if (0..=83).contains(&id) {
            Some(id)
        } else {
            None
        }
    }

    /// Làm tròn vị trí/độ dài nhịp hỗ trợ cả lưới móc kép (1/4 phách) lẫn chùm ba (1/3 và 1/6 phách)
    fn lam_tron_nhip(nhip: f32) -> f32 {
        let nhip = nhip.max(0.0);
        let luoi_4 = (nhip * 4.0).round() / 4.0;
        let lech_4 = (nhip - luoi_4).abs();

        let luoi_6 = (nhip * 6.0).round() / 6.0;
        let lech_6 = (nhip - luoi_6).abs();

        if lech_4 <= 0.045 && lech_4 <= lech_6 + 0.008 {
            return (luoi_4 * 1000.0).round() / 1000.0;
        }
        if lech_6 <= 0.045 {
            return (luoi_6 * 1000.0).round() / 1000.0;
        }
        let luoi_8 = (nhip * 8.0).round() / 8.0;
        if (nhip - luoi_8).abs() <= 0.03 {
            return (luoi_8 * 1000.0).round() / 1000.0;
        }
        (nhip * 100.0).round() / 100.0
    }

    /// Xác định dấu hóa ưu tiên từ KeySignature tại thời điểm tick (chỉ khóa cho các phím đen thuộc hóa biểu)
    fn dau_hoa_tu_hoa_bieu(id_not: i32, tick: u64, cac_hoa_bieu: &[SuKienHoaBieu]) -> String {
        if !co_thang_giang(id_not) || cac_hoa_bieu.is_empty() {
            return String::new();
        }
        let pos = cac_hoa_bieu.partition_point(|h| h.tick <= tick);
        let Some(hb) = pos.checked_sub(1).and_then(|i| cac_hoa_bieu.get(i)) else {
            return String::new();
        };
        let bac = id_not.rem_euclid(12);
        if hb.so_dau < 0 {
            // Thứ tự dấu giáng: Bb(10), Eb(3), Ab(8), Db(1), Gb(6)
            const THU_TU_GIANG: [i32; 5] = [10, 3, 8, 1, 6];
            let so_luong = (-hb.so_dau).clamp(0, 5) as usize;
            if THU_TU_GIANG[..so_luong].contains(&bac) {
                return String::from("giang");
            }
        } else if hb.so_dau > 0 {
            // Thứ tự dấu thăng: F#(6), C#(1), G#(8), D#(3), A#(10)
            const THU_TU_THANG: [i32; 5] = [6, 1, 8, 3, 10];
            let so_luong = hb.so_dau.clamp(0, 5) as usize;
            if THU_TU_THANG[..so_luong].contains(&bac) {
                return String::from("thang");
            }
        }
        String::new()
    }

    fn chuyen_not_tho_sang_json(
        not_tho: NotThoMidi,
        ban_do_tempo: &BanDoTempo,
        bpm_chinh: f32,
        cac_hoa_bieu: &[SuKienHoaBieu],
    ) -> NotNhacJson {
        let giay_bd = ban_do_tempo.tick_sang_giay(not_tho.tick_bat_dau);
        let giay_kt = ban_do_tempo.tick_sang_giay(not_tho.tick_ket_thuc);

        let he_so_nhip = (bpm_chinh as f64) / 60.0;
        let nhip_bd_tho = (giay_bd * he_so_nhip) as f32;
        let do_dai_tho = ((giay_kt - giay_bd).max(0.0) * he_so_nhip) as f32;

        let nhip_dich = Self::lam_tron_nhip(nhip_bd_tho);
        let mut nhip_giu = Self::lam_tron_nhip(do_dai_tho);
        if nhip_giu <= 0.5 {
            nhip_giu = 0.0;
        }

        let dau_hoa = Self::dau_hoa_tu_hoa_bieu(not_tho.id_not, not_tho.tick_bat_dau, cac_hoa_bieu);

        NotNhacJson {
            id_not: not_tho.id_not,
            mau_not: String::from("1"),
            nhip_dich,
            nhip_giu,
            chuyen_not: 0,
            dau_hoa,
            ten_khac: String::new(),
        }
    }

    fn nhan_dien_tay_tu_ten_track(ten: &str) -> Option<bool> {
        let l = ten.to_lowercase();
        let la_phai = l.contains("right")
            || l.contains("treble")
            || l.contains("tay phai")
            || l.contains("tay phải")
            || l == "rh"
            || l.ends_with(" rh")
            || l.starts_with("rh ");
        let la_trai = l.contains("left")
            || l.contains("bass")
            || l.contains("tay trai")
            || l.contains("tay trái")
            || l == "lh"
            || l.ends_with(" lh")
            || l.starts_with("lh ");
        match (la_phai, la_trai) {
            (true, false) => Some(true),
            (false, true) => Some(false),
            _ => None,
        }
    }

    fn gan_hai_track_vao_hai_tay(
        t1_ten: &str,
        mut t1: Vec<NotNhacJson>,
        t2_ten: &str,
        mut t2: Vec<NotNhacJson>,
    ) -> (Vec<NotNhacJson>, Vec<NotNhacJson>) {
        match (
            Self::nhan_dien_tay_tu_ten_track(t1_ten),
            Self::nhan_dien_tay_tu_ten_track(t2_ten),
        ) {
            (Some(true), Some(false)) => return (t1, t2),
            (Some(false), Some(true)) => return (t2, t1),
            _ => {}
        }

        let tb_t1 = if t1.is_empty() {
            0.0
        } else {
            t1.iter().map(|n| n.id_not as f32).sum::<f32>() / (t1.len() as f32)
        };
        let tb_t2 = if t2.is_empty() {
            0.0
        } else {
            t2.iter().map(|n| n.id_not as f32).sum::<f32>() / (t2.len() as f32)
        };
        if tb_t1 < tb_t2 {
            std::mem::swap(&mut t1, &mut t2);
        }
        (t1, t2)
    }

    /// Tách danh sách track MIDI thành 2 khuông: ưu tiên 2 track piano gốc; nếu >2 hoặc 1 track thì gộp và tách thông minh theo hợp âm
    fn tach_hai_khuong(
        cac_track: &mut Vec<(String, bool, Vec<NotNhacJson>)>,
    ) -> (Vec<NotNhacJson>, Vec<NotNhacJson>) {
        if cac_track.len() == 2 {
            let (ten2, _, not2) = cac_track.pop().unwrap();
            let (ten1, _, not1) = cac_track.pop().unwrap();
            return Self::gan_hai_track_vao_hai_tay(&ten1, not1, &ten2, not2);
        }

        if cac_track.len() > 2 {
            let chi_so_piano: Vec<usize> = cac_track
                .iter()
                .enumerate()
                .filter(|(_, (_, la_piano, _))| *la_piano)
                .map(|(idx, _)| idx)
                .collect();

            if chi_so_piano.len() == 2 {
                let i1 = chi_so_piano[0];
                let i2 = chi_so_piano[1];
                let ten1 = cac_track[i1].0.clone();
                let ten2 = cac_track[i2].0.clone();
                let not1 = std::mem::take(&mut cac_track[i1].2);
                let not2 = std::mem::take(&mut cac_track[i2].2);
                return Self::gan_hai_track_vao_hai_tay(&ten1, not1, &ten2, not2);
            }

            // Gộp tất cả track piano (hoặc tất cả track nếu không rõ nhạc cụ) để không đánh rơi nốt
            let dung_loc_piano = !chi_so_piano.is_empty();
            let mut tat_ca: Vec<NotNhacJson> = Vec::new();
            for (_, la_piano, ds) in cac_track.drain(..) {
                if !dung_loc_piano || la_piano {
                    tat_ca.extend(ds);
                }
            }
            return Self::tach_mot_luong_theo_hop_am(tat_ca);
        }

        let mot_luong = cac_track.pop().map(|(_, _, ds)| ds).unwrap_or_default();
        Self::tach_mot_luong_theo_hop_am(mot_luong)
    }

    /// Tách 1 luồng nốt gộp thành Tay phải (K1) và Tay trái (K2) quanh Đô giữa (36), giữ gọn hợp âm hẹp (<= 10 bán âm) trên cùng 1 tay
    fn tach_mot_luong_theo_hop_am(mut ds: Vec<NotNhacJson>) -> (Vec<NotNhacJson>, Vec<NotNhacJson>) {
        ds.sort_by(|a, b| {
            a.nhip_dich
                .partial_cmp(&b.nhip_dich)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.id_not.cmp(&b.id_not))
        });

        let mut k1: Vec<NotNhacJson> = Vec::new();
        let mut k2: Vec<NotNhacJson> = Vec::new();
        let mut i = 0;
        while i < ds.len() {
            let nhip_ht = ds[i].nhip_dich;
            let mut j = i + 1;
            while j < ds.len() && (ds[j].nhip_dich - nhip_ht).abs() <= 0.01 {
                j += 1;
            }

            let min_id = ds[i].id_not;
            let max_id = ds[j - 1].id_not;
            let do_rong = max_id - min_id;

            if j - i >= 2 && do_rong <= 10 {
                // Hợp âm gọn trong 1 bàn tay -> giữ nguyên cả hợp âm cùng 1 khuông theo tâm cao độ
                let tam = (min_id + max_id) / 2;
                if tam >= 36 {
                    k1.extend(ds[i..j].iter().cloned());
                } else {
                    k2.extend(ds[i..j].iter().cloned());
                }
            } else {
                for not in &ds[i..j] {
                    if not.id_not >= 36 {
                        k1.push(not.clone());
                    } else {
                        k2.push(not.clone());
                    }
                }
            }
            i = j;
        }
        (k1, k2)
    }

    /// Sắp xếp, gộp các nốt trùng nhau cùng (id_not, nhip_dich) và cắt đuôi nếu đè lên lần đánh tiếp theo của chính phím đó
    fn lam_sach_va_chong_chong_lan(ds_not: &mut Vec<NotNhacJson>) {
        if ds_not.is_empty() {
            return;
        }

        ds_not.sort_by(|a, b| {
            a.nhip_dich
                .partial_cmp(&b.nhip_dich)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.id_not.cmp(&b.id_not))
        });

        let mut ds_sach: Vec<NotNhacJson> = Vec::with_capacity(ds_not.len());
        for not in ds_not.drain(..) {
            if let Some(ton_tai) = ds_sach
                .iter_mut()
                .rev()
                .take_while(|n| (not.nhip_dich - n.nhip_dich).abs() <= 0.01)
                .find(|n| n.id_not == not.id_not)
            {
                ton_tai.nhip_giu = ton_tai.nhip_giu.max(not.nhip_giu);
                if ton_tai.dau_hoa.is_empty() && !not.dau_hoa.is_empty() {
                    ton_tai.dau_hoa = not.dau_hoa;
                }
            } else {
                ds_sach.push(not);
            }
        }

        // Nếu 1 nốt giữ kéo dài đè qua lần bấm kế tiếp của chính phím đó -> cắt gọn đuôi ngay trước lần bấm mới
        let mut vi_tri_cuoi_theo_phim: HashMap<i32, usize> = HashMap::new();
        for idx in 0..ds_sach.len() {
            let id = ds_sach[idx].id_not;
            let nhip_moi = ds_sach[idx].nhip_dich;
            if let Some(&idx_cu) = vi_tri_cuoi_theo_phim.get(&id) {
                let not_cu = &mut ds_sach[idx_cu];
                if not_cu.nhip_giu > 0.0 && not_cu.nhip_dich + not_cu.nhip_giu > nhip_moi - 0.05 {
                    let giu_moi = Self::lam_tron_nhip((nhip_moi - not_cu.nhip_dich - 0.1).max(0.0));
                    not_cu.nhip_giu = if giu_moi <= 0.5 { 0.0 } else { giu_moi };
                }
            }
            vi_tri_cuoi_theo_phim.insert(id, idx);
        }

        *ds_not = ds_sach;
    }

    /// Tự động gán màu ngón tay chuẩn piano 1–5 (1 = Ngón cái .. 5 = Ngón út), đối xứng Tay phải / Tay trái
    fn gan_mau_ngon_tay_tu_dong(ds_not: &mut [NotNhacJson], la_tay_phai: bool) {
        if ds_not.is_empty() {
            return;
        }

        // Nhìn trước cụm nốt mở đầu (tối đa 6 nốt trong phạm vi 5 phím trắng) để đặt neo thế tay tự nhiên cho cả nét đi lên lẫn đi xuống
        let hang_dau = id_sang_hang_phim_trang(ds_not[0].id_not, false);
        let mut min_hang_dau = hang_dau;
        let mut max_hang_dau = hang_dau;
        for not in ds_not.iter().take(6) {
            let h = id_sang_hang_phim_trang(not.id_not, not.dau_hoa == "giang");
            let t_min = min_hang_dau.min(h);
            let t_max = max_hang_dau.max(h);
            if t_max - t_min <= 4 {
                min_hang_dau = t_min;
                max_hang_dau = t_max;
            } else {
                break;
            }
        }
        let mut neo_hang: i32 = min_hang_dau;
        let mut id_truoc: Option<i32> = None;
        let mut ngon_truoc: i32 = if la_tay_phai { 1 } else { 5 };

        let mut i = 0;
        while i < ds_not.len() {
            let nhip_ht = ds_not[i].nhip_dich;
            let mut j = i + 1;
            while j < ds_not.len() && (ds_not[j].nhip_dich - nhip_ht).abs() <= 0.01 {
                j += 1;
            }

            let so_not = j - i;
            if so_not == 1 {
                let id = ds_not[i].id_not;
                let hang = id_sang_hang_phim_trang(id, ds_not[i].dau_hoa == "giang");

                if id_truoc == Some(id) {
                    // Lặp lại đúng cùng 1 phím -> giữ nguyên ngón vừa đánh
                    ds_not[i].mau_not = ngon_truoc.to_string();
                } else {
                    if hang < neo_hang {
                        neo_hang = hang;
                    } else if hang > neo_hang + 4 {
                        neo_hang = hang - 4;
                    }

                    let buoc = (hang - neo_hang).clamp(0, 4);
                    let mut ngon = if la_tay_phai { 1 + buoc } else { 5 - buoc };

                    // Tránh dùng trùng ngón cho 2 cao độ khác nhau liền kề nếu còn ngón kề hợp lệ
                    if let Some(id_cu) = id_truoc {
                        if ngon == ngon_truoc {
                            if id > id_cu {
                                let ngon_moi = if la_tay_phai {
                                    (ngon + 1).min(5)
                                } else {
                                    (ngon - 1).max(1)
                                };
                                ngon = ngon_moi;
                            } else if id < id_cu {
                                let ngon_moi = if la_tay_phai {
                                    (ngon - 1).max(1)
                                } else {
                                    (ngon + 1).min(5)
                                };
                                ngon = ngon_moi;
                            }
                        }
                    }

                    ds_not[i].mau_not = ngon.to_string();
                    ngon_truoc = ngon;
                    id_truoc = Some(id);
                }
            } else {
                // Hợp âm nhiều nốt (ds_not[i..j] đã được sắp xếp theo id_not tăng dần)
                let min_hang = id_sang_hang_phim_trang(ds_not[i].id_not, false);
                let max_hang = id_sang_hang_phim_trang(ds_not[j - 1].id_not, false);
                neo_hang = min_hang;

                let cac_ngon = Self::phan_bo_ngon_hop_am(so_not, max_hang - min_hang, la_tay_phai);
                for (offset, ngon) in cac_ngon.into_iter().enumerate() {
                    ds_not[i + offset].mau_not = ngon.to_string();
                }
                id_truoc = Some(ds_not[j - 1].id_not);
                ngon_truoc = ds_not[j - 1].mau_not.parse::<i32>().unwrap_or(1);
            }

            i = j;
        }
    }

    fn phan_bo_ngon_hop_am(so_not: usize, do_rong_hang: i32, la_tay_phai: bool) -> Vec<i32> {
        let mut ngon_tay_phai: Vec<i32> = match so_not {
            0 => Vec::new(),
            1 => vec![1],
            2 => {
                if do_rong_hang <= 1 {
                    vec![1, 2]
                } else if do_rong_hang <= 2 {
                    vec![1, 3]
                } else if do_rong_hang <= 3 {
                    vec![1, 4]
                } else {
                    vec![1, 5]
                }
            }
            3 => {
                if do_rong_hang <= 3 {
                    vec![1, 2, 4]
                } else {
                    vec![1, 3, 5]
                }
            }
            4 => {
                if la_tay_phai {
                    vec![1, 2, 3, 5]
                } else {
                    return vec![5, 3, 2, 1];
                }
            }
            _ => (0..so_not)
                .map(|k| {
                    let t = (k as f32) / ((so_not - 1) as f32);
                    (1.0 + t * 4.0).round().clamp(1.0, 5.0) as i32
                })
                .collect(),
        };

        if !la_tay_phai {
            // Đối xứng tay trái: 1↔5, 2↔4, 3↔3 (từ trái sang phải: 5 -> 1)
            for n in &mut ngon_tay_phai {
                *n = 6 - *n;
            }
        }
        ngon_tay_phai
    }

    fn tim_mien_khoi_dau(ds_not: &[NotNhacJson], mac_dinh: i32) -> i32 {
        let Some(not_dau) = ds_not.first() else {
            return dua_ve_phim_trang(mac_dinh);
        };
        let mut min_id = not_dau.id_not;
        let mut max_id = not_dau.id_not;

        for not in ds_not.iter().take(16) {
            let tam_min = min_id.min(not.id_not);
            let tam_max = max_id.max(not.id_not);
            let hang_min = id_sang_hang_phim_trang(tam_min, false);
            let hang_max = id_sang_hang_phim_trang(tam_max, false);
            if hang_max - hang_min <= 16 {
                min_id = tam_min;
                max_id = tam_max;
            } else {
                break;
            }
        }
        dua_ve_phim_trang(min_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use midly::num::{u15, u24, u28, u4, u7};
    use midly::{Format, Header, TrackEvent};

    fn tao_smf_bytes(tpq: u16, tracks: Vec<Vec<TrackEvent<'_>>>) -> Vec<u8> {
        let smf = Smf {
            header: Header::new(Format::Parallel, Timing::Metrical(u15::new(tpq))),
            tracks,
        };
        let mut buf = Vec::new();
        smf.write_std(&mut buf).expect("ghi SMF thất bại");
        buf
    }

    fn note_on(delta: u32, ch: u8, key: u8, vel: u8) -> TrackEvent<'static> {
        TrackEvent {
            delta: u28::new(delta),
            kind: TrackEventKind::Midi {
                channel: u4::new(ch),
                message: MidiMessage::NoteOn {
                    key: u7::new(key),
                    vel: u7::new(vel),
                },
            },
        }
    }

    fn note_off(delta: u32, ch: u8, key: u8) -> TrackEvent<'static> {
        TrackEvent {
            delta: u28::new(delta),
            kind: TrackEventKind::Midi {
                channel: u4::new(ch),
                message: MidiMessage::NoteOff {
                    key: u7::new(key),
                    vel: u7::new(0),
                },
            },
        }
    }

    #[test]
    fn test_bo_kenh_trong_va_giu_quang_tam() {
        let tpq = 480;
        let track_piano = vec![
            // Quãng tám C4 (60) + C5 (72) đồng thời - không được bóp mất C5!
            note_on(0, 0, 60, 90),
            note_on(0, 0, 72, 90),
            note_off(480, 0, 60),
            note_off(0, 0, 72),
            // Nốt trống trên kênh 10 (ch=9) phải bị bỏ qua
            note_on(0, 9, 36, 100),
            note_off(240, 9, 36),
        ];

        let bytes = tao_smf_bytes(tpq, vec![track_piano]);
        let mut reader = MIDIRead::new("test.mid", "", "", "");
        assert!(reader.khoi_tao_tu_bytes(&bytes));

        let mut ids_k1: Vec<i32> = reader
            .khuong_1
            .iter()
            .filter(|n| n.id_not != 100)
            .map(|n| n.id_not)
            .collect();
        ids_k1.sort();
        assert_eq!(ids_k1, vec![36, 48]); // Giữ nguyên cả C4 (36) và C5 (48)
        assert!(reader.khuong_2.is_empty()); // Nốt trống kênh 10 đã bị lọc
    }

    #[test]
    fn test_bpm_chu_dao_khi_co_ritardando_cuoi_bai() {
        let tpq = 480;
        let track = vec![
            // 120 BPM (500_000 us) cho 4 phách đầu
            TrackEvent {
                delta: u28::new(0),
                kind: TrackEventKind::Meta(MetaMessage::Tempo(u24::new(500_000))),
            },
            note_on(0, 0, 60, 90),
            note_off(1920, 0, 60),
            // Chậm dần cuối bài còn 60 BPM (1_000_000 us) trong 1 phách cuối
            TrackEvent {
                delta: u28::new(0),
                kind: TrackEventKind::Meta(MetaMessage::Tempo(u24::new(1_000_000))),
            },
            note_on(0, 0, 64, 90),
            note_off(480, 0, 64),
        ];

        let bytes = tao_smf_bytes(tpq, vec![track]);
        let mut reader = MIDIRead::new("ritard.mid", "", "", "");
        assert!(reader.khoi_tao_tu_bytes(&bytes));
        assert_eq!(reader.bpm, 120.0);
        // Nốt cuối ngân 1 giây ở 60 BPM = 2.0 phách ở 120 BPM
        let not_cuoi = reader.khuong_1.iter().filter(|n| n.id_not != 100).last().unwrap();
        assert!((not_cuoi.nhip_giu - 2.0).abs() < 0.05);
    }

    #[test]
    fn test_chum_ba_va_hoa_bieu_giang_va_ngon_doi_xung() {
        let tpq = 480;
        let track_rh = vec![
            TrackEvent {
                delta: u28::new(0),
                kind: TrackEventKind::Meta(MetaMessage::TrackName(b"Right Hand")),
            },
            // Hóa biểu Fa trưởng (-1 dấu giáng -> Bb)
            TrackEvent {
                delta: u28::new(0),
                kind: TrackEventKind::Meta(MetaMessage::KeySignature(-1, false)),
            },
            // Chùm ba: 0, 160, 320 ticks (0.0, 0.333, 0.667 phách) gồm F4, A4, Bb4
            note_on(0, 0, 65, 90),
            note_off(160, 0, 65),
            note_on(0, 0, 69, 90),
            note_off(160, 0, 69),
            note_on(0, 0, 70, 90), // Bb4 = id 46
            note_off(160, 0, 70),
        ];
        let track_lh = vec![
            TrackEvent {
                delta: u28::new(0),
                kind: TrackEventKind::Meta(MetaMessage::TrackName(b"Left Hand")),
            },
            // Hợp âm Đô trưởng tay trái: C3 (48), E3 (52), G3 (55) -> ngón 5, 3, 1
            note_on(0, 1, 48, 80),
            note_on(0, 1, 52, 80),
            note_on(0, 1, 55, 80),
            // Không có NoteOff cho G3 để kiểm tra chốt nốt cuối track
            note_off(960, 1, 48),
            note_off(0, 1, 52),
        ];

        let bytes = tao_smf_bytes(tpq, vec![track_rh, track_lh]);
        let mut reader = MIDIRead::new("triplet.mid", "", "", "");
        assert!(reader.khoi_tao_tu_bytes(&bytes));

        let rh: Vec<&NotNhacJson> = reader.khuong_1.iter().filter(|n| n.id_not != 100).collect();
        assert_eq!(rh.len(), 3);
        assert!((rh[1].nhip_dich - 0.333).abs() < 0.01);
        assert!((rh[2].nhip_dich - 0.667).abs() < 0.01);
        assert_eq!(rh[2].dau_hoa, "giang");

        let mut lh: Vec<(i32, &str)> = reader
            .khuong_2
            .iter()
            .filter(|n| n.id_not != 100)
            .map(|n| (n.id_not, n.mau_not.as_str()))
            .collect();
        lh.sort_by_key(|(id, _)| *id);
        // G3 chưa có NoteOff vẫn được chốt đủ, và C3=5 (út), E3=3 (giữa), G3=1 (cái)
        assert_eq!(lh, vec![(24, "5"), (28, "3"), (31, "1")]);
    }

    #[test]
    fn test_time_signature_an_toan_va_phim_88_va_cat_duoi() {
        let tpq = 480;
        let track = vec![
            // TimeSignature lỗi (2^40) không được gây panic
            TrackEvent {
                delta: u28::new(0),
                kind: TrackEventKind::Meta(MetaMessage::TimeSignature(4, 40, 24, 8)),
            },
            // TimeSignature hợp lệ kế tiếp (3/4) được nhận
            TrackEvent {
                delta: u28::new(0),
                kind: TrackEventKind::Meta(MetaMessage::TimeSignature(3, 2, 24, 8)),
            },
            // Phím A0 (MIDI 21) -> gập lên A1 (id 9); C8 (MIDI 108) -> gập xuống C7 (id 72)
            note_on(0, 0, 21, 80),
            note_on(0, 0, 108, 80),
            note_off(480, 0, 21),
            note_off(0, 0, 108),
        ];

        let bytes = tao_smf_bytes(tpq, vec![track]);
        let mut reader = MIDIRead::new("edge.mid", "", "", "");
        assert!(reader.khoi_tao_tu_bytes(&bytes));
        assert_eq!(reader.loai_vach_nhip, "3/4");
        assert!(reader.khuong_1.iter().any(|n| n.id_not == 72));
        assert!(reader.khuong_2.iter().any(|n| n.id_not == 9));
    }

    #[test]
    fn test_legato_retrigger_va_nhieu_hon_2_track() {
        let tpq = 480;
        let t_strings = vec![
            TrackEvent {
                delta: u28::new(0),
                kind: TrackEventKind::Midi {
                    channel: u4::new(2),
                    message: MidiMessage::ProgramChange { program: u7::new(48) }, // Strings
                },
            },
            note_on(0, 2, 60, 70),
            note_off(1920, 2, 60),
        ];
        let t_piano_rh = vec![
            TrackEvent {
                delta: u28::new(0),
                kind: TrackEventKind::Midi {
                    channel: u4::new(0),
                    message: MidiMessage::ProgramChange { program: u7::new(0) }, // Acoustic Grand
                },
            },
            // Legato re-trigger: NoteOn thứ 2 đến trước NoteOff thứ 1
            note_on(0, 0, 64, 90),
            note_on(480, 0, 64, 90),
            note_off(480, 0, 64),
        ];
        let t_piano_lh = vec![
            TrackEvent {
                delta: u28::new(0),
                kind: TrackEventKind::Midi {
                    channel: u4::new(1),
                    message: MidiMessage::ProgramChange { program: u7::new(0) },
                },
            },
            note_on(0, 1, 48, 85),
            note_off(960, 1, 48),
        ];

        let bytes = tao_smf_bytes(tpq, vec![t_strings, t_piano_rh, t_piano_lh]);
        let mut reader = MIDIRead::new("multi.mid", "", "", "");
        assert!(reader.khoi_tao_tu_bytes(&bytes));

        let rh: Vec<&NotNhacJson> = reader.khuong_1.iter().filter(|n| n.id_not != 100).collect();
        let lh: Vec<&NotNhacJson> = reader.khuong_2.iter().filter(|n| n.id_not != 100).collect();
        assert_eq!(rh.len(), 2); // Cả 2 nốt E4 legato đều giữ lại, không bị mất nốt đầu
        assert_eq!(lh.len(), 1); // Chọn đúng track Piano LH, không nhầm sang track Strings
        assert_eq!(lh[0].id_not, 24);
    }
}

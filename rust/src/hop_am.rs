use std::collections::HashSet;

pub struct HopAm;

impl HopAm {
    pub fn kiem_tra(danh_sach_phim: &HashSet<i32>) -> String {
        if danh_sach_phim.len() < 2 {
            return String::new();
        }

        let ten_not: [&str; 12] = [
            "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
        ];

        // 1. Tìm nốt bass (nốt trầm nhất đang bấm)
        let phim_bass = *danh_sach_phim.iter().min().unwrap();
        let not_bass = phim_bass.rem_euclid(12);

        // Đưa về cao độ cơ bản (0..11) và loại bỏ trùng lặp (nốt trùng quãng tám)
        let mut cac_not_co_ban: Vec<i32> = danh_sach_phim
            .iter()
            .map(|&not| not.rem_euclid(12))
            .collect();
        cac_not_co_ban.sort_unstable();
        cac_not_co_ban.dedup();

        // Nếu bấm nhiều phím nhưng cùng 1 tên nốt (VD: C3 + C4) thì không phải hợp âm
        if cac_not_co_ban.len() < 2 {
            return String::new();
        }

        // 2. Thư viện công thức hợp âm bằng bitmask
        const MAJOR: u16 = (1 << 0) | (1 << 4) | (1 << 7);
        const MINOR: u16 = (1 << 0) | (1 << 3) | (1 << 7);
        const AUG: u16   = (1 << 0) | (1 << 4) | (1 << 8);
        const DIM: u16   = (1 << 0) | (1 << 3) | (1 << 6);
        const SUS4: u16  = (1 << 0) | (1 << 5) | (1 << 7);
        const SUS2: u16  = (1 << 0) | (1 << 2) | (1 << 7);

        const DOM7: u16  = MAJOR | (1 << 10);
        const MAJ7: u16  = MAJOR | (1 << 11);
        const MIN7: u16  = MINOR | (1 << 10);
        const M7B5: u16  = DIM   | (1 << 10);

        const POWER5: u16   = (1 << 0) | (1 << 7);
        const DOM7_NO5: u16 = (1 << 0) | (1 << 4) | (1 << 10);
        const MAJ6: u16     = MAJOR | (1 << 9);
        const MIN6: u16     = MINOR | (1 << 9);
        const DIM7: u16     = DIM   | (1 << 9);
        const ADD9: u16     = MAJOR | (1 << 2);
        const MINADD9: u16  = MINOR | (1 << 2);
        const MMAJ7: u16    = MINOR | (1 << 11);

        // 3. Ưu tiên nốt bass làm gốc trước
        let mut cac_not_uu_tien = vec![not_bass];
        for &not in &cac_not_co_ban {
            if not != not_bass {
                cac_not_uu_tien.push(not);
            }
        }

        for not_goc in cac_not_uu_tien {
            let mut bitmask: u16 = 0;

            for &not in &cac_not_co_ban {
                let khoang_cach = (not - not_goc).rem_euclid(12);
                bitmask |= 1 << khoang_cach;
            }

            // Không hiện hợp âm đảo cho Power Chord 2 nốt (tránh E + A hiện thành A5/E)
            if bitmask == POWER5 && not_goc != not_bass {
                continue;
            }

            let loai_hop_am: &str = match bitmask {
                MAJOR => "",
                MINOR => "m",
                AUG => "aug",
                DIM => "dim",
                SUS4 => "sus4",
                SUS2 => "sus2",
                DOM7 => "7",
                MAJ7 => "maj7",
                MIN7 => "m7",
                M7B5 => "m7b5",
                POWER5 => "5",
                DOM7_NO5 => "7(no5)",
                MAJ6 => "6",
                MIN6 => "m6",
                DIM7 => "dim7",
                ADD9 => "add9",
                MINADD9 => "madd9",
                MMAJ7 => "mMaj7",
                _ => continue,
            };

            let ten_goc = ten_not[not_goc as usize];

            // 4. Trả về đúng chuẩn ký hiệu hợp âm (không ghép số quãng tám)
            if not_goc != not_bass {
                let ten_bass = ten_not[not_bass as usize];
                return format!("{}{}/{}", ten_goc, loai_hop_am, ten_bass); // VD: C/E, Am/C
            } else {
                return format!("{}{}", ten_goc, loai_hop_am); // VD: Cm, A5, Gmaj7
            }
        }

        String::new()
    }
}
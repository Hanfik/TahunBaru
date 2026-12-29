//! Logika waktu murni (tanpa API browser) supaya bisa di-test dengan `cargo test`.

/// Sisa waktu dalam (hari, jam, menit, detik).
/// Dibulatkan ke atas: angka 00:00:00:00 baru muncul tepat saat pergantian tahun.
pub fn split(remaining_ms: f64) -> (u64, u64, u64, u64) {
    let total = (remaining_ms.max(0.0) / 1000.0).ceil() as u64;
    (total / 86_400, total / 3_600 % 24, total / 60 % 60, total % 60)
}

/// Tahun yang dirayakan di judul. Sepanjang Januari masih mengucapkan tahun
/// yang baru saja mulai; setelahnya menyambut tahun berikutnya.
/// `month0`: 0 = Januari.
pub fn greeting_year(year: i32, month0: u32) -> i32 {
    if month0 == 0 {
        year
    } else {
        year + 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn membagi_sisa_waktu() {
        assert_eq!(split(0.0), (0, 0, 0, 0));
        assert_eq!(split(-5_000.0), (0, 0, 0, 0));
        assert_eq!(split(1.0), (0, 0, 0, 1));
        assert_eq!(split(90_061_000.0), (1, 1, 1, 1));
        assert_eq!(split(365.0 * 86_400_000.0), (365, 0, 0, 0));
    }

    #[test]
    fn judul_tahun() {
        assert_eq!(greeting_year(2026, 11), 2027); // Desember 2026
        assert_eq!(greeting_year(2027, 0), 2027); // Januari 2027
        assert_eq!(greeting_year(2027, 1), 2028); // Februari 2027
    }
}

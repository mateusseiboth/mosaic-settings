//! Textos de quantidade como o telefone mostra: "1,2 GB", "512 bytes".

const UNITS: [&str; 4] = ["KB", "MB", "GB", "TB"];

/// Unidades de 1024, como o Windows: uma casa decimal abaixo de 100.
pub fn format_bytes(bytes: u64) -> String {
    if bytes < 1024 {
        return format!("{bytes} bytes");
    }
    let mut value = bytes as f64 / 1024.0;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    format!("{} {}", format_decimal(value), UNITS[unit])
}

fn format_decimal(value: f64) -> String {
    let tenths = (value * 10.0).round() / 10.0;
    if tenths >= 100.0 {
        return format!("{value:.0}");
    }
    format!("{tenths:.1}").replace('.', ",")
}

#[cfg(test)]
mod tests {
    use super::*;

    const KIB: u64 = 1024;
    const MIB: u64 = KIB * 1024;
    const GIB: u64 = MIB * 1024;
    const TIB: u64 = GIB * 1024;

    #[test]
    fn small_sizes_are_shown_in_bytes() {
        assert_eq!(format_bytes(0), "0 bytes");
        assert_eq!(format_bytes(512), "512 bytes");
        assert_eq!(format_bytes(1023), "1023 bytes");
    }

    #[test]
    fn below_one_hundred_shows_one_decimal_with_comma() {
        assert_eq!(format_bytes(KIB), "1,0 KB");
        assert_eq!(format_bytes(KIB + KIB / 2), "1,5 KB");
        assert_eq!(format_bytes(GIB + GIB / 5), "1,2 GB");
        assert_eq!(format_bytes(12 * MIB + 3 * MIB / 10), "12,3 MB");
    }

    #[test]
    fn from_one_hundred_on_shows_whole_numbers() {
        assert_eq!(format_bytes(123 * GIB), "123 GB");
        assert_eq!(format_bytes(512 * MIB), "512 MB");
    }

    #[test]
    fn rounding_up_to_one_hundred_drops_the_decimal() {
        // 99,96 MB arredonda para 100,0: vira "100 MB".
        assert_eq!(format_bytes(104_816_640), "100 MB");
    }

    #[test]
    fn moves_to_the_next_unit_at_1024() {
        assert_eq!(format_bytes(MIB), "1,0 MB");
        assert_eq!(format_bytes(5 * TIB), "5,0 TB");
        assert_eq!(format_bytes(2048 * TIB), "2048 TB");
    }
}

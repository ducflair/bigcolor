use bigcolor::{accessibility, readability, BigColor};

#[test]
fn black_and_white_have_exact_maximum_contrast() {
    let white = BigColor::from_rgb(255, 255, 255, 1.0);
    let black = BigColor::from_rgb(0, 0, 0, 1.0);

    assert_eq!(white.get_luminance(), 1.0);
    assert_eq!(black.get_luminance(), 0.0);
    assert_eq!(white.get_contrast_ratio(&black), 21.0);
    assert_eq!(black.get_contrast_ratio(&white), 21.0);
    assert_eq!(accessibility::get_contrast_ratio(&white, &black), 21.0);
    assert_eq!(readability(&white, &black), 21.0);
    assert_eq!(white.get_contrast_ratio(&white), 1.0);

    let nearly_white = BigColor::from_rgb(254, 254, 254, 1.0);
    assert!(nearly_white.get_contrast_ratio(&black) < 21.0);
}

#[test]
fn contrast_color_intensity_interpolates_towards_black_or_white() {
    for (base, expected) in [
        ("#f5f5f5", ["#808080", "#404040", "#000000"]),
        ("#181818", ["#808080", "#bfbfbf", "#ffffff"]),
    ] {
        let color = BigColor::new(base);
        for (intensity, hex) in [0.0, 0.5, 1.0].into_iter().zip(expected) {
            assert_eq!(
                color.get_contrast_color(intensity).to_hex_string(false),
                hex
            );
        }
    }
}

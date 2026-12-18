use bigcolor::{BigColor, ColorFormat};

#[test]
fn opaque_extremes_are_constants() {
    const EXTREMES: [(BigColor, u8, &str); 2] = [
        (BigColor::BLACK, 0, "#000000"),
        (BigColor::WHITE, 255, "#ffffff"),
    ];

    for (color, channel, hex) in EXTREMES {
        assert!(color.is_valid());
        assert_eq!(color.get_alpha(), 1.0);
        assert_eq!(color.to_hex_string(false), hex);
        assert_eq!(color, BigColor::from_rgb(channel, channel, channel, 1.0));
    }
}

#[test]
fn approximate_equality_matches_nearby_colors() {
    let white = BigColor::WHITE;
    let near_white = BigColor::new("#fdfdfd");
    assert_ne!(near_white, white);
    assert!(near_white.approx_eq(&white, 0.01));
    assert!(white.approx_eq(&near_white, 0.01));
    assert!(!near_white.approx_eq(&white, 0.0));
    assert!(white.approx_eq(&white, 0.0));
    assert!(!BigColor::BLACK.approx_eq(&white, 0.01));

    let hue_before = BigColor::from_oklch(0.5, 0.1, 359.0, 1.0);
    let hue_after = BigColor::from_oklch(0.5, 0.1, 1.0, 1.0);
    assert!(hue_before.approx_eq(&hue_after, 0.004));
    assert!(!hue_before.approx_eq(&hue_after, 0.003));

    let gray_a = BigColor::from_oklch(0.5, 0.0, 0.0, 1.0);
    let gray_b = BigColor::from_oklch(0.5, 0.0, 120.0, 1.0);
    assert!(gray_a.approx_eq(&gray_b, 0.0));
}

#[test]
fn approximate_equality_checks_alpha_and_rejects_invalid_inputs() {
    let mut translucent = BigColor::WHITE;
    translucent.set_alpha(0.75);
    assert!(translucent.approx_eq(&BigColor::WHITE, 0.25));
    assert!(!translucent.approx_eq(&BigColor::WHITE, 0.24));

    assert!(!BigColor::default().approx_eq(&BigColor::BLACK, 0.1));
    assert!(!BigColor::BLACK.approx_eq(&BigColor::default(), 0.1));
    for tolerance in [-1.0, f32::NAN, f32::INFINITY] {
        assert!(!BigColor::BLACK.approx_eq(&BigColor::BLACK, tolerance));
    }
}

#[test]
fn red_formats_convert_to_the_same_color() {
    for input in [
        "#FF0000",
        "#f00",
        "rgb(255, 0, 0)",
        "hsl(0, 100%, 50%)",
        "hsv(0, 100%, 100%)",
        "hsb(0, 100%, 100%)",
        "cmyk(0%, 100%, 100%, 0%)",
    ] {
        let red = BigColor::new(input);
        assert!(red.is_valid(), "{input}");
        assert_eq!(red.to_hex_string(false), "#ff0000", "{input}");
        assert_eq!(red.to_hsl_string(), "hsl(0, 100%, 50%)", "{input}");
        assert_eq!(red.to_hsv_string(), "hsv(0, 100%, 100%)", "{input}");
        assert_eq!(red.to_hsb_string(), "hsb(0, 100%, 100%)", "{input}");
        assert_eq!(red.to_oklch_string(), "oklch(63% 0.26 29)", "{input}");
    }
}

#[test]
fn space_separated_hsl_matches_function_syntax() {
    let color = BigColor::new("0 0% 12%");
    assert_eq!(color.get_format(), ColorFormat::HSL);
    assert_eq!(color, BigColor::new("hsl(0, 0%, 12%)"));
    assert_eq!(color.to_hex_string(false), "#1e1e1e");
}

#[test]
fn color_formats_convert_to_rgb() {
    for (input, rgb) in [
        ("rgb(6%, 43%, 96%)", "rgb(15, 110, 245)"),
        ("hsv(217, 89%, 96%)", "rgb(27, 110, 245)"),
        ("hsb(217, 89%, 96%)", "rgb(27, 110, 245)"),
        ("cmyk(100%, 50%, 0%, 20%)", "rgb(0, 102, 204)"),
        ("oklch(70% 0.2 30)", "rgb(255, 97, 77)"),
    ] {
        let color = BigColor::new(input);
        assert!(color.is_valid(), "{input}");
        assert_eq!(color.to_rgb_string(), rgb, "{input}");
    }
}

#[test]
fn cmyk_round_trips_primary_secondary_and_neutral_colors() {
    for (hex, channels) in [
        ("#ff0000", (0.0, 100.0, 100.0, 0.0)),
        ("#00ff00", (100.0, 0.0, 100.0, 0.0)),
        ("#0000ff", (100.0, 100.0, 0.0, 0.0)),
        ("#ffff00", (0.0, 0.0, 100.0, 0.0)),
        ("#00ffff", (100.0, 0.0, 0.0, 0.0)),
        ("#ff00ff", (0.0, 100.0, 0.0, 0.0)),
        ("#000000", (0.0, 0.0, 0.0, 100.0)),
        ("#ffffff", (0.0, 0.0, 0.0, 0.0)),
    ] {
        let color = BigColor::new(hex);
        let cmyk = color.to_cmyk();
        assert_eq!((cmyk.c, cmyk.m, cmyk.y, cmyk.k), channels, "{hex}");
        let round_trip = BigColor::from_cmyk(cmyk.c, cmyk.m, cmyk.y, cmyk.k, cmyk.a);
        assert_eq!(round_trip.to_hex_string(false), hex);
    }
}

#[test]
fn peniko_conversion_round_trips_rgba() {
    let peniko = peniko::Color::from_rgba8(26, 110, 245, 128);
    let color = bigcolor::conversion::from_peniko_color(&peniko);
    assert_eq!(color.to_hex8_string(false), "#1a6ef580");
    let round_trip: peniko::Color = bigcolor::conversion::to_peniko_color(&color);
    assert_eq!(round_trip.to_rgba8(), peniko.to_rgba8());
}

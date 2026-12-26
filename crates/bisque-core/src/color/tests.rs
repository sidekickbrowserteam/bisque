use super::*;
use crate::color::Channel::{Alpha, Blue, Brightness, Green, Hue, Lightness, Red, Saturation};

fn parse(text: &str) -> Color {
    Color::parse(text).unwrap_or_else(|| panic!("{text}"))
}

#[track_caller]
fn same(text: &str, space: ColorSpace, written: &str) {
    assert_eq!(parse(text).to(space).to_string(), written);
}

#[test]
fn react_aria_hex_colors() {
    for (text, rgba, hex) in [
        ("#abc", [170, 187, 204, 255], "#AABBCC"),
        ("#abc9", [170, 187, 204, 153], "#AABBCC"),
        ("#abcdef", [171, 205, 239, 255], "#ABCDEF"),
        ("#abcdef99", [171, 205, 239, 153], "#ABCDEF"),
    ] {
        let color = parse(text);
        assert_eq!((color.rgba(), color.hex().as_str()), (rgba, hex));
        assert_eq!(color.hexa(), format!("{hex}{:02X}", rgba[3]));
    }
    assert!((parse("#abc9").alpha() - 0.6).abs() < 1e-9);
    assert_eq!(Color::parse_hex(" ABCDEF "), Color::parse("#abcdef"), "as people type it");
    for wrong in ["#ggg", "#", "#a", "#ab", "#abcde", "#abcdefa", "#abcdef999", "abc", "##abc", "#äöü"] {
        assert_eq!(Color::parse(wrong), None, "{wrong}");
    }
}

#[test]
fn react_aria_colors_in_brackets() {
    for text in [
        "rgb(128, 128, 0)",
        "rgba(128, 128, 0, 0.5)",
        "hsl(120, 100%, 50%)",
        "hsla(120, 100%, 50%, 0.5)",
        "hsb(120, 100%, 50%)",
        "hsba(120, 100%, 50%, 0.5)",
        "hsl(360, 100%, 50%)",
        "hsb(360, 100%, 50%)",
    ] {
        assert_eq!(parse(text).to_string(), text);
    }
    // "normalizes … value by clamping"
    for (text, is) in [
        ("rgba(300, -10, 0, 4)", "rgb(255, 0, 0)"),
        ("hsla(-400, 120%, -4%, -1)", "hsla(320, 100%, 0%, 0)"),
        ("hsba(-400, 120%, -4%, -1)", "hsba(320, 100%, 0%, 0)"),
    ] {
        assert_eq!(parse(text).to_string(), is);
    }
    for wrong in
        ["rgb(a, b, c)", "rgba(0, 0, 0, abc)", "rgb(, , )", "rgb(1, 2)", "hsl(1, 2, 3)", "hsl(1, 2%, 3%", "rgb(inf, nan, 1e3)", "lab(1, 2, 3)", "", "("]
    {
        assert_eq!(Color::parse(wrong), None, "{wrong}");
    }
}

#[test]
fn zag_the_ways_of_css() {
    for (text, is) in [
        ("rgb(255 0 0)", "rgb(255, 0, 0)"),
        ("rgb(255, 0, 0, 0.5)", "rgba(255, 0, 0, 0.5)"),
        ("rgb(255 0 0 / 0.5)", "rgba(255, 0, 0, 0.5)"),
        ("rgba(255  0   0/50%)", "rgba(255, 0, 0, 0.5)"),
        ("rgba(255, 0, 0, 50%)", "rgba(255, 0, 0, 0.5)"),
        ("rgb(100% 0% 0%)", "rgb(255, 0, 0)"),
        ("rgb(300, -10, 0, 2)", "rgb(255, 0, 0)"),
        ("hsl(10deg 50% 50% / 50%)", "hsla(10, 50%, 50%, 0.5)"),
        ("hsla(10, 50%, 50%, .5)", "hsla(10, 50%, 50%, 0.5)"),
        ("hsb(10 50% 50% / 0.5)", "hsba(10, 50%, 50%, 0.5)"),
    ] {
        assert_eq!(parse(text).to_string(), is, "{text}");
    }
    for (text, hex) in [("rgb(10%, 20%, 30%)", "#1A334D"), ("rgb(10.5, 20, 30)", "#0B141E"), ("rgb(127.5, 127.5, 127.5)", "#808080")] {
        assert_eq!(parse(text).hex(), hex, "{text}");
    }
    assert_eq!(parse("rgb(127.5, 0, 0, 0.5)").hexa(), "#80000080");
    for wrong in [
        "rgb(1, 2, 3, 0.5, 9)",
        "rgb(1 2 3 / 0.5 / 1)",
        "rgb(1, 2, 3 / 0.5)",
        "rgb(1 2)",
        "rgb()",
        "rgb(0x10, 0, 0)",
        "rgb(1, 2, 3",
        "hsl(10a5, 50%, 50%)",
        "hsl(10, 50%, 50%)x",
        "hsl(10%, 50%, 50%)",
        "hsb(10, 50%)",
    ] {
        assert_eq!(Color::parse(wrong), None, "{wrong}");
    }
}

#[test]
fn react_aria_one_number_changes() {
    let color = parse("hsl(120, 100%, 50%)").with(Hue, 200.0);
    assert_eq!(color.to_string(), "hsl(200, 100%, 50%)");
    assert_eq!(color.with(Alpha, 0.25).to_string(), "hsla(200, 100%, 50%, 0.25)");
    assert_eq!(color.with(Hue, 400.0).get(Hue), 40.0);
    assert_eq!(color.with(Saturation, 400.0).get(Saturation), 100.0);
    assert_eq!(color.with(Lightness, f64::NAN).get(Lightness), 0.0);
    let red = parse("hsb(0, 100%, 100%)").with(Green, 255.0);
    assert_eq!((red.space(), red.hex().as_str()), (ColorSpace::Rgb, "#FFFF00"));
    assert_eq!((red.get(Hue), red.get(Lightness), red.get(Brightness), red.get(Blue)), (60.0, 50.0, 100.0, 0.0));
}

#[test]
fn react_aria_conversions() {
    use ColorSpace::{Hsb, Hsl, Rgb};
    same("hsl(0, 0%, 0%)", Rgb, "rgb(0, 0, 0)");
    same("hsl(0, 1%, 0%)", Rgb, "rgb(0, 0, 0)");
    same("hsl(0, 0%, 100%)", Rgb, "rgb(255, 255, 255)");
    same("hsb(0, 0%, 0%)", Rgb, "rgb(0, 0, 0)");
    same("hsb(0, 1%, 0%)", Rgb, "rgb(0, 0, 0)");
    same("hsb(0, 0%, 100%)", Rgb, "rgb(255, 255, 255)");
    same("rgb(0, 0, 0)", Hsl, "hsl(0, 0%, 0%)");
    same("rgb(0, 1, 0)", Hsl, "hsl(120, 100%, 0.2%)");
    same("rgb(20, 40, 60)", Hsl, "hsl(210, 50%, 15.69%)");
    same("rgb(0, 0, 0)", Hsb, "hsb(0, 0%, 0%)");
    same("rgb(0, 1, 0)", Hsb, "hsb(120, 100%, 0.39%)");
    same("rgb(20, 40, 60)", Hsb, "hsb(210, 66.67%, 23.53%)");
    same("hsl(0, 0%, 0%)", Hsb, "hsb(0, 0%, 0%)");
    same("hsl(0, 1%, 0%)", Hsb, "hsb(0, 0%, 0%)");
    same("hsb(0, 0%, 0%)", Hsl, "hsl(0, 0%, 0%)");
    same("hsb(0, 1%, 0%)", Hsl, "hsl(0, 0%, 0%)");
}

/// "can perform round trips": here to the last bit, for every fifth of each number.
#[test]
fn react_aria_there_and_back_is_the_same_color() {
    for r in (0..=255u8).step_by(5) {
        for g in (0..=255u8).step_by(5) {
            for b in (0..=255u8).step_by(5) {
                let color = Color::from_rgb([r, g, b]);
                for (first, second) in [(ColorSpace::Hsb, ColorSpace::Hsl), (ColorSpace::Hsl, ColorSpace::Hsb)] {
                    let there = color.to(first);
                    assert_eq!(there.rgba(), [r, g, b, 255], "{there}");
                    let further = there.to(second);
                    assert_eq!(further.rgba(), [r, g, b, 255], "{further}");
                    for (channel, value) in further.space().channels().into_iter().zip(further.values) {
                        assert!((0.0..=channel.max() + 1e-9).contains(&value), "{further}");
                    }
                }
            }
        }
    }
}

#[test]
fn a_grey_keeps_the_hue_it_had() {
    let blue = parse("hsb(240, 80%, 60%)");
    let grey = blue.with(Saturation, 0.0);
    assert_eq!((grey.get(Hue), grey.hex().as_str()), (240.0, "#999999"));
    let black = blue.with(Brightness, 0.0);
    assert_eq!((black.get(Hue), black.get(Saturation), black.hex().as_str()), (240.0, 80.0, "#000000"));
    // One that was typed has none, and takes that of the colour before it.
    assert_eq!(parse("#808080").after(&blue).get(Hue), 240.0);
    let typed = parse("#000").after(&blue);
    assert_eq!((typed.get(Hue), typed.get(Saturation), typed.hex().as_str()), (240.0, 80.0, "#000000"));
    let white = parse("#fff").after(&parse("hsl(240, 80%, 60%)"));
    assert_eq!((white.get(Hue), white.get(Saturation), white.hex().as_str()), (240.0, 80.0, "#FFFFFF"));
    let other = parse("#f00").after(&blue);
    assert_eq!((other.space(), other.get(Hue), other.get(Saturation)), (ColorSpace::Hsb, 0.0, 100.0));
    assert_eq!(parse("#808080").after(&parse("#123456")).to_string(), "rgb(128, 128, 128)");
}

/// The colours that CSS has names for, and some more.
#[test]
fn react_aria_names() {
    for (color, name) in [
        ("#FFFF00", "very light vibrant yellow"),
        ("#800080", "dark vibrant magenta"),
        ("#FF0000", "vibrant red"),
        ("#800000", "dark vibrant red"),
        ("#FF00FF", "light vibrant magenta"),
        ("#008000", "dark vibrant green"),
        ("#00FF00", "very light vibrant green"),
        ("#808000", "yellow green"),
        ("#000080", "very dark vibrant blue"),
        ("#0000FF", "dark vibrant blue"),
        ("#008080", "dark grayish cyan"),
        ("#00FFFF", "very light vibrant cyan"),
        ("#faebd7", "light pale orange yellow"),
        ("#7fffd4", "very light green cyan"),
        ("#8a2be2", "dark vibrant purple"),
        ("#a52a2a", "dark vibrant red"),
        ("#5f9ea0", "grayish cyan"),
        ("#7fff00", "very light vibrant green"),
        ("#d2691e", "vibrant brown"),
        ("#ff7f50", "light vibrant red orange"),
        ("#6495ed", "cyan blue"),
        ("#dc143c", "vibrant red"),
        ("#00ffff", "very light vibrant cyan"),
        ("#00008b", "very dark vibrant blue"),
        ("#008b8b", "grayish cyan"),
        ("#b8860b", "brown yellow"),
        ("#a9a9a9", "light gray"),
        ("#006400", "dark green"),
        ("#bdb76b", "light pale yellow green"),
        ("#8b008b", "dark vibrant magenta"),
        ("#556b2f", "dark grayish yellow green"),
        ("#ff8c00", "vibrant orange"),
        ("#9932cc", "dark vibrant purple magenta"),
        ("#8b0000", "dark vibrant red"),
        ("#e9967a", "light red orange"),
        ("#8fbc8f", "light pale green"),
        ("#483d8b", "dark purple"),
        ("#2f4f4f", "dark grayish cyan"),
        ("#00ced1", "light cyan"),
        ("#ff1493", "vibrant pink"),
        ("#00bfff", "light vibrant cyan blue"),
        ("#696969", "dark gray"),
        ("#1e90ff", "vibrant cyan blue"),
        ("#b22222", "dark vibrant red"),
        ("#228b22", "vibrant green"),
        ("#ffd700", "very light vibrant yellow"),
        ("#daa520", "orange yellow"),
        ("#808080", "gray"),
        ("#adff2f", "very light vibrant yellow green"),
        ("#ff69b4", "light vibrant pink"),
        ("#cd5c5c", "red"),
        ("#4b0082", "dark vibrant purple"),
        ("#f0e68c", "very light yellow"),
        ("#e6e6fa", "very light pale purple"),
        ("#7cfc00", "very light vibrant green"),
        ("#90ee90", "very light vibrant green"),
        ("#ffa07a", "light red orange"),
        ("#778899", "grayish cyan blue"),
        ("#32cd32", "light vibrant green"),
        ("#0000cd", "dark vibrant blue"),
        ("#9370db", "vibrant purple"),
        ("#00fa9a", "very light vibrant green cyan"),
        ("#48d1cc", "light cyan"),
        ("#c71585", "vibrant pink"),
        ("#191970", "very dark blue"),
        ("#ffe4b5", "light pale orange yellow"),
        ("#6b8e23", "yellow green"),
        ("#ffa500", "vibrant orange"),
        ("#ff4500", "vibrant red orange"),
        ("#98fb98", "very light vibrant green"),
        ("#afeeee", "very light pale cyan"),
        ("#ffefd5", "light pale orange yellow"),
        ("#cd853f", "brown"),
        ("#4169e1", "vibrant blue"),
        ("#8b4513", "dark brown"),
        ("#f4a460", "orange"),
        ("#6a5acd", "dark vibrant purple"),
        ("#ff6347", "vibrant red orange"),
        ("#d2b48c", "grayish orange yellow"),
        ("#008080", "dark grayish cyan"),
        ("#ee82ee", "light vibrant magenta"),
        ("#9acd32", "light vibrant yellow green"),
        ("hsl(30, 0%, 22.5%)", "dark gray"),
        ("hsl(30, 50%, 100%)", "white"),
        ("hsl(30, 100%, 0%)", "black"),
        ("#E78B8B", "light red"),
        ("#E7E7B8", "very light pale yellow"),
        ("hsl(30, 39%, 25%)", "dark grayish brown"),
        ("hsl(30, 100%, 50%)", "vibrant orange"),
        ("hsl(30, 100%, 80%)", "light pale orange"),
        ("hsb(200, 60%, 62%)", "grayish cyan blue"),
        ("hsb(0, 100%, 100%)", "vibrant red"),
        ("hsba(0, 100%, 100%, 0.2)", "vibrant red"),
    ] {
        assert_eq!(parse(color).name().english(), name, "{color}");
    }
    assert!((parse("hsba(0, 100%, 100%, 0.2)").name().transparent - 0.8).abs() < 1e-9);
}

#[test]
fn a_hue_has_a_name_on_grey_too() {
    assert_eq!(parse("hsb(240, 0%, 50%)").hue_name(), Tone::Blue);
    assert_eq!(parse("hsb(0, 100%, 0%)").hue_name(), Tone::Red);
    assert_eq!(parse("hsb(360, 100%, 100%)").hue_name(), Tone::Red);
    let all: std::collections::HashSet<Tone> = (0..=360).map(|h| Color::new(ColorSpace::Hsb, [f64::from(h), 100.0, 100.0], 1.0).hue_name()).collect();
    assert!(all.len() > 12 && !all.contains(&Tone::Gray), "{all:?}");
}

#[test]
fn battle_any_text_is_read_or_refused_and_any_number_fits() {
    let mut rng = 0x1234_5678_9abc_def1_u64;
    let mut next = move |n: usize| {
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        (rng % n as u64) as usize
    };
    let bits = ["#", "a", "F", "0", "9", "rgb(", "hsla(", "hsb(", ")", ",", "%", "-", ".", " ", "é", "360", "1e9"];
    for _ in 0..20_000 {
        let text: String = (0..next(9)).map(|_| bits[next(bits.len())]).collect();
        if let Some(color) = Color::parse(&text) {
            assert_eq!(Color::parse(&color.hexa()).map(|c| c.rgba()), Some(color.rgba()), "{text}");
        }
    }
    let odd = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1.0, 0.0, 1e300, 1e-300, 359.999, 360.0, 361.0, 50.0];
    let channels = [Hue, Saturation, Lightness, Brightness, Red, Green, Blue, Alpha];
    let mut color = Color::default();
    for _ in 0..50_000 {
        let channel = channels[next(8)];
        color = color.with(channel, odd[next(odd.len())]);
        for c in channels {
            let value = color.get(c);
            assert!((0.0..=c.max() + 1e-9).contains(&value), "{c:?} of {color} is {value}");
        }
        let _ = (color.name().english(), color.hue_name());
    }
}

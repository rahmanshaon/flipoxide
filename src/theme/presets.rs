//! Built-in color combinations.
use super::style::Palette;

/// Available palette choices.
pub const NAMES: [&str; 9] = [
    "Classic Black",
    "Light",
    "Midnight Blue",
    "Retro Orange",
    "Solarized",
    "Neon",
    "Forest",
    "Wood",
    "Custom",
];

/// RGB values for background, cards, digits, accent and hinge.
pub fn preset(index: usize) -> Palette {
    let (background, card, digit, accent, hinge) = match index {
        1 => (0xeeeef2, 0xffffff, 0x20232a, 0x9d3821, 0xd2d4da),
        2 => (0x091226, 0x1c3254, 0xe0eeff, 0x78c7ff, 0x050f1f),
        3 => (0x21150f, 0x482617, 0xffab57, 0xffb676, 0x150d09),
        4 => (0x002b36, 0x073e48, 0xfdf6e3, 0xf3c75c, 0x001f26),
        5 => (0x100c1d, 0x261940, 0x7bffe5, 0xf790ff, 0x0a0611),
        6 => (0x0c1d19, 0x1d382d, 0xe3f9d5, 0xa6e693, 0x091613),
        7 => (0x261c19, 0x46322b, 0xffe3c0, 0xf0bd86, 0x190f0d),
        _ => (0x101114, 0x27292e, 0xf7f5ef, 0xff8867, 0x0a0b0d),
    };
    Palette {
        background,
        card,
        digit,
        accent,
        hinge,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn readable_digits() {
        for (i, name) in NAMES.iter().enumerate().take(NAMES.len() - 1) {
            let p = preset(i);
            assert!(p.contrast() > 4.5, "{name}");
        }
    }
}

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

const MAX_CUSTOM: usize = 12;
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Palette {
    pub id: String,
    pub name: String,
    pub dark: bool,
    pub custom: bool,
    pub background: u32,
    pub surface: u32,
    pub accent: u32,
    pub accent2: u32,
}
pub fn presets() -> Vec<Palette> {
    [
        (
            "obsidian", "Obsidian", true, 0xff0d0d0f, 0xff18181c, 0xffe2b857, 0xffd98e73,
        ),
        (
            "midnight", "Midnight", true, 0xff0b0f14, 0xff141a22, 0xff4fd1c5, 0xff8f9bff,
        ),
        (
            "sunset", "Sunset", true, 0xff150b20, 0xff22122f, 0xffff6b9d, 0xffffb86b,
        ),
        (
            "neon", "Neon", true, 0xff0a0b1f, 0xff14173b, 0xffb06cff, 0xff3ddcff,
        ),
        (
            "paper", "Paper", false, 0xfff4f6f8, 0xffffffff, 0xff0b7a71, 0xff5b5bd6,
        ),
        (
            "sky", "Sky", false, 0xfff0f5ff, 0xffffffff, 0xff2a5fe0, 0xffd9542f,
        ),
    ]
    .into_iter()
    .map(
        |(id, name, dark, background, surface, accent, accent2)| Palette {
            id: id.into(),
            name: name.into(),
            dark,
            custom: false,
            background,
            surface,
            accent,
            accent2,
        },
    )
    .collect()
}
pub fn normalize_id(id: Option<&str>) -> String {
    match id {
        None | Some("system" | "wallpaper") => "obsidian",
        Some(id) => id,
    }
    .into()
}
pub fn effective_id(
    chosen: &str,
    follow: bool,
    system_dark: bool,
    dark: &str,
    light: &str,
    custom: &[Palette],
) -> String {
    let all = presets();
    let find = |id: &str| all.iter().chain(custom).find(|p| p.id == id);
    if !follow {
        return find(chosen).map_or("obsidian", |p| p.id.as_str()).into();
    }
    let requested = if system_dark { dark } else { light };
    find(requested)
        .filter(|p| p.dark == system_dark)
        .map_or(if system_dark { "obsidian" } else { "paper" }, |p| {
            p.id.as_str()
        })
        .into()
}
pub fn luminance(color: u32) -> f64 {
    let channel = |shift: u32| {
        let v = ((color >> shift) & 255) as f64 / 255.;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    channel(16) * 0.2126 + channel(8) * 0.7152 + channel(0) * 0.0722
}
pub fn contrast(a: u32, b: u32) -> f64 {
    let a = luminance(a);
    let b = luminance(b);
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}
fn best_text(bg: u32) -> u32 {
    let soft = if contrast(0xffe7ebf1, bg) >= contrast(0xff14181f, bg) {
        0xffe7ebf1
    } else {
        0xff14181f
    };
    if contrast(soft, bg) >= 4.6 {
        soft
    } else if contrast(0xffffffff, bg) >= contrast(0xff000000, bg) {
        0xffffffff
    } else {
        0xff000000
    }
}
fn on_color(bg: u32) -> u32 {
    [0xffffffff, 0xff10141a, 0xff000000]
        .into_iter()
        .max_by(|a, b| contrast(*a, bg).total_cmp(&contrast(*b, bg)))
        .unwrap()
}
fn mix(a: u32, b: u32, t: f64) -> u32 {
    let channel = |shift: u32| {
        let av = ((a >> shift) & 255) as f64;
        let bv = ((b >> shift) & 255) as f64;
        ((av * (1. - t) + bv * t).round() as u32).min(255)
    };
    0xff000000 | (channel(16) << 16) | (channel(8) << 8) | channel(0)
}
pub fn from_colors(
    id: &str,
    name: &str,
    background: u32,
    surface: u32,
    accent: u32,
    accent2: u32,
) -> Palette {
    let surface = surface | 0xff000000;
    let name = if name.trim().is_empty() {
        "My palette"
    } else {
        name.trim()
    };
    Palette {
        id: id.into(),
        name: name.chars().take(20).collect(),
        dark: luminance(best_text(surface)) > 0.5,
        custom: true,
        background: background | 0xff000000,
        surface,
        accent: accent | 0xff000000,
        accent2: accent2 | 0xff000000,
    }
}
pub struct Scheme {
    pub background: u32,
    pub surface: u32,
    pub primary: u32,
    pub secondary: u32,
    pub on_background: u32,
    pub on_surface: u32,
    pub on_primary: u32,
    pub on_secondary: u32,
    pub primary_container: u32,
    pub secondary_container: u32,
    pub on_primary_container: u32,
    pub on_secondary_container: u32,
    pub muted: u32,
    pub outline: u32,
    pub outline_variant: u32,
}
pub fn scheme(p: &Palette) -> Scheme {
    let on_surface = best_text(p.surface);
    let dark = luminance(on_surface) > 0.5;
    let primary_container = mix(p.surface, p.accent, if dark { 0.30 } else { 0.16 });
    let secondary_container = mix(p.surface, p.accent2, if dark { 0.28 } else { 0.16 });
    let muted = mix(on_surface, p.surface, 0.30);
    Scheme {
        background: p.background,
        surface: p.surface,
        primary: p.accent,
        secondary: p.accent2,
        on_background: best_text(p.background),
        on_surface,
        on_primary: on_color(p.accent),
        on_secondary: on_color(p.accent2),
        primary_container,
        secondary_container,
        on_primary_container: on_color(primary_container),
        on_secondary_container: on_color(secondary_container),
        muted: if contrast(muted, p.surface) < 4.5 {
            on_surface
        } else {
            muted
        },
        outline: mix(p.surface, on_surface, 0.32),
        outline_variant: mix(p.surface, on_surface, 0.14),
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopPalette {
    pub id: String,
    pub name: String,
    pub dark: bool,
    pub bg: String,
    pub surface: String,
    pub accent: String,
    pub text: String,
    pub on_accent: String,
}

impl DesktopPalette {
    pub fn fits(&self, key: &str) -> bool {
        match key {
            "palette" => true,
            "palette_dark" => self.dark,
            "palette_light" => !self.dark,
            _ => false,
        }
    }
}

impl Palette {
    fn desktop_text(&self, minimum: f64) -> Option<u32> {
        [best_text(self.surface), 0xff000000, 0xffffffff]
            .into_iter()
            .find(|&color| {
                contrast(color, self.background) >= minimum
                    && contrast(color, self.surface) >= minimum
            })
    }

    pub fn desktop(&self) -> Option<DesktopPalette> {
        // The desktop uses one foreground across its canvas, controls and dialogs.
        let contrast_on_both =
            |color| contrast(color, self.background).min(contrast(color, self.surface));
        let text = self.desktop_text(7.0).or_else(|| self.desktop_text(4.5))?;
        // The accent also serves as link text and the focus outline.
        let accent = (0..16)
            .map(|step| mix(self.accent, text, f64::from(step) / 16.0))
            .find(|&color| contrast_on_both(color) >= 4.5)
            .unwrap_or(text);
        let css = |color| format!("#{:06x}", color & 0x00ffffff);
        Some(DesktopPalette {
            id: self.id.clone(),
            name: self.name.clone(),
            dark: luminance(text) > 0.5,
            bg: css(self.background),
            surface: css(self.surface),
            accent: css(accent),
            text: css(text),
            on_accent: css(on_color(accent)),
        })
    }
}
pub fn hsv(h: f64, s: f64, v: f64) -> u32 {
    let h = if h.is_finite() {
        h.rem_euclid(360.)
    } else {
        0.
    };
    let s = if s.is_finite() { s.clamp(0., 1.) } else { 0. };
    let v = if v.is_finite() { v.clamp(0., 1.) } else { 0. };
    let c = v * s;
    let x = c * (1. - ((h / 60.) % 2. - 1.).abs());
    let m = v - c;
    let (r, g, b) = match h {
        h if h < 60. => (c, x, 0.),
        h if h < 120. => (x, c, 0.),
        h if h < 180. => (0., c, x),
        h if h < 240. => (0., x, c),
        h if h < 300. => (x, 0., c),
        _ => (c, 0., x),
    };
    let ch = |f: f64| (((f + m) * 255.).round() as u32).min(255);
    0xff000000 | (ch(r) << 16) | (ch(g) << 8) | ch(b)
}
pub fn to_hsv(argb: u32) -> [f64; 3] {
    let r = ((argb >> 16) & 255) as f64 / 255.;
    let g = ((argb >> 8) & 255) as f64 / 255.;
    let b = (argb & 255) as f64 / 255.;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let d = max - min;
    let h = if d == 0. {
        0.
    } else if max == r {
        60. * ((g - b) / d).rem_euclid(6.)
    } else if max == g {
        60. * ((b - r) / d + 2.)
    } else {
        60. * ((r - g) / d + 4.)
    };
    [h, if max == 0. { 0. } else { d / max }, max]
}
pub fn suggest(dark: bool, accent_hue: i32, background_hue: i32, tint: i32) -> [u32; 4] {
    let ah = accent_hue.rem_euclid(360) as f64;
    let bh = background_hue.rem_euclid(360) as f64;
    let t = tint.clamp(0, 100) as f64 / 100.;
    let bg = if dark {
        hsv(bh, t * 0.35, 0.07 + 0.05 * t)
    } else {
        hsv(bh, t * 0.12, 0.98 - 0.03 * t)
    };
    let surface = if dark {
        hsv(bh, t * 0.30, 0.11 + 0.06 * t)
    } else {
        hsv(bh, t * 0.05, 1.)
    };
    let readable = |h: f64, mut sat: f64, mut v: f64| {
        let mut c = hsv(h, sat, v);
        if dark {
            while sat > 0.05 && contrast(c, bg) < 4.5 {
                sat -= 0.03;
                c = hsv(h, sat, v);
            }
        } else {
            while v > 0.2 && (contrast(c, bg) < 4.5 || contrast(c, 0xffffffff) < 4.7) {
                v -= 0.03;
                c = hsv(h, sat, v);
            }
        }
        c
    };
    [
        bg,
        surface,
        readable(ah, 0.62, if dark { 0.95 } else { 0.78 }),
        readable((ah + 40.) % 360., 0.55, if dark { 0.98 } else { 0.80 }),
    ]
}
pub fn to_hex(color: u32) -> String {
    format!("#{:06X}", color & 0xffffff)
}
pub fn parse_hex(text: &str) -> Option<u32> {
    let text = text.trim().strip_prefix('#').unwrap_or(text.trim());
    let text = if text.len() == 3 {
        text.chars().flat_map(|c| [c, c]).collect::<String>()
    } else {
        text.into()
    };
    if text.len() != 6 || !text.bytes().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    u32::from_str_radix(&text, 16).ok().map(|v| v | 0xff000000)
}
#[derive(Debug, PartialEq, Eq)]
pub enum PaletteError {
    Invalid,
    TooLarge,
    TooMany,
    DuplicateId,
}
pub struct DecodedPalettes {
    pub palettes: Vec<Palette>,
    pub omitted: usize,
    positions: Vec<usize>,
}
fn encode_custom_row(palette: &Palette) -> Value {
    json!({
        "id":palette.id,"name":palette.name,"bg":palette.background as i32,
        "surface":palette.surface as i32,"accent":palette.accent as i32,"accent2":palette.accent2 as i32
    })
}
pub fn encode_custom(palettes: &[Palette]) -> Result<String, PaletteError> {
    let custom: Vec<_> = palettes.iter().filter(|p| p.custom).collect();
    if custom.len() > MAX_CUSTOM {
        return Err(PaletteError::TooMany);
    }
    let mut known = std::collections::HashSet::new();
    let mut rows = Vec::new();
    for p in custom {
        if !known.insert(&p.id) {
            return Err(PaletteError::DuplicateId);
        }
        rows.push(encode_custom_row(p));
    }
    let text = serde_json::to_string(&rows).map_err(|_| PaletteError::Invalid)?;
    let decoded = decode_custom(&text)?;
    if decoded.omitted > 0 {
        return Err(PaletteError::Invalid);
    }
    Ok(text)
}
pub fn decode_custom(text: &str) -> Result<DecodedPalettes, PaletteError> {
    decode_custom_rows(&read_custom_rows(text)?)
}
fn read_custom_rows(text: &str) -> Result<Vec<Value>, PaletteError> {
    if text.len() > 200_000 {
        return Err(PaletteError::TooLarge);
    }
    serde_json::from_str(text).map_err(|_| PaletteError::Invalid)
}
fn decode_custom_rows(rows: &[Value]) -> Result<DecodedPalettes, PaletteError> {
    let mut out = Vec::new();
    let mut omitted = 0;
    let mut positions = Vec::new();
    let mut ids = std::collections::HashSet::new();
    let presets = presets();
    for (position, r) in rows.iter().enumerate() {
        let parse = || {
            let id = r["id"]
                .as_str()
                .filter(|id| crate::follow::safe_id(id) && !presets.iter().any(|p| p.id == *id))?;
            let name = r["name"].as_str()?;
            let number = |key: &str| {
                r[key]
                    .as_i64()
                    .filter(|n| *n >= i32::MIN as i64 && *n <= u32::MAX as i64)
                    .map(|n| n as u32)
            };
            let c = if r.get("bg").is_some() {
                [
                    number("bg")?,
                    number("surface")?,
                    number("accent")?,
                    number("accent2")?,
                ]
            } else {
                let int = |key: &str| r[key].as_i64().and_then(|v| i32::try_from(v).ok());
                suggest(r["dark"].as_bool()?, int("ah")?, int("bh")?, int("tint")?)
            };
            Some(from_colors(id, name, c[0], c[1], c[2], c[3]))
        };
        if let Some(p) = parse() {
            if !ids.insert(p.id.clone()) {
                return Err(PaletteError::DuplicateId);
            }
            out.push(p);
            positions.push(position);
        } else {
            omitted += 1;
        }
    }
    if out.len() > MAX_CUSTOM {
        return Err(PaletteError::TooMany);
    }
    Ok(DecodedPalettes {
        palettes: out,
        omitted,
        positions,
    })
}

#[derive(Deserialize)]
pub struct DesktopPaletteDraft {
    pub name: String,
    pub background: String,
    pub surface: String,
    pub accent: String,
    pub accent2: String,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum DesktopPaletteChange {
    Save {
        id: Option<String>,
        draft: DesktopPaletteDraft,
    },
    Remove {
        id: String,
    },
}

#[derive(Debug, PartialEq, Eq)]
pub enum DesktopPaletteEditError {
    Contrast,
    Full,
    Invalid,
    Missing,
}

pub(crate) struct EditedPalettes {
    pub json: String,
    pub id: String,
    pub dark: Option<bool>,
}

impl DesktopPaletteChange {
    pub(crate) fn apply(&self, text: &str) -> Result<EditedPalettes, DesktopPaletteEditError> {
        use DesktopPaletteEditError::{Contrast, Full, Invalid, Missing};
        let mut rows = read_custom_rows(text).map_err(|_| Invalid)?;
        let decoded = decode_custom_rows(&rows).map_err(|_| Invalid)?;
        let position = |id: &str| {
            decoded
                .palettes
                .iter()
                .position(|entry| entry.id == id)
                .map(|index| decoded.positions[index])
                .ok_or(Missing)
        };
        let dark;
        let id = match self {
            Self::Save { id, draft } => {
                let name = draft.name.trim();
                if name.is_empty()
                    || name.chars().count() > 20
                    || name.chars().any(char::is_control)
                {
                    return Err(Invalid);
                }
                let color = |text: &str| parse_hex(text).ok_or(Invalid);
                let position = id.as_deref().map(position).transpose()?;
                if position.is_none() && decoded.palettes.len() == MAX_CUSTOM {
                    return Err(Full);
                }
                let id = id.clone().unwrap_or_else(|| {
                    let occupied: std::collections::HashSet<_> =
                        rows.iter().filter_map(|row| row["id"].as_str()).collect();
                    (1..)
                        .map(|number| format!("desktop-{number}"))
                        .find(|candidate| !occupied.contains(candidate.as_str()))
                        .expect("finite occupied IDs")
                });
                let palette = from_colors(
                    &id,
                    name,
                    color(&draft.background)?,
                    color(&draft.surface)?,
                    color(&draft.accent)?,
                    color(&draft.accent2)?,
                );
                let text = palette.desktop_text(7.0).ok_or(Contrast)?;
                dark = Some(luminance(text) > 0.5);
                let mut row = encode_custom_row(&palette);
                if let Some(position) = position {
                    let original = rows[position].as_object_mut().ok_or(Invalid)?;
                    // Retain compatible metadata from profiles written by newer clients.
                    original.append(row.as_object_mut().ok_or(Invalid)?);
                } else {
                    rows.push(row);
                }
                id
            }
            Self::Remove { id } => {
                rows.remove(position(id)?);
                dark = None;
                id.clone()
            }
        };
        let json = serde_json::to_string(&rows).map_err(|_| Invalid)?;
        if json.len() > 200_000 {
            return Err(Invalid);
        }
        Ok(EditedPalettes { json, id, dark })
    }
}

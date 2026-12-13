//! CopyWheel's drawing colors and egui widget styles.

use crate::store::Theme;
use eframe::egui::{self, Color32, CornerRadius, Stroke};

pub(super) const TRANSPARENT: Color32 = Color32::TRANSPARENT;

const ACCENT_LIGHT: Color32 = hex(0x0FA89A);
const ACCENT_DARK: Color32 = ACCENT_GRADIENT.0;
// Premultiplied for egui's gamma-space blending.
const ACCENT_SOFT_LIGHT: Color32 = Color32::from_rgba_premultiplied(2, 20, 18, 30);
const ACCENT_SOFT_DARK: Color32 = Color32::from_rgba_premultiplied(5, 35, 32, 46);
const ON_ACCENT: Color32 = hex(0x06201D);
const ACCENT_GRADIENT: (Color32, Color32) = (hex(0x19C2B0), hex(0x0E8F84));

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum Skin {
    Flat,
    Machined,
    Bolted,
    Neon,
    Glass,
    Porcelain,
    Pads,
    Watermelon,
    Mandarin,
}

impl Skin {
    pub(super) fn is_pads(self) -> bool {
        matches!(self, Self::Porcelain | Self::Pads)
    }

    pub(super) fn has_name_pill(self) -> bool {
        self.is_pads() || matches!(self, Self::Watermelon | Self::Mandarin)
    }
}

pub(super) struct Palette {
    pub skin: Skin,
    pub corner_screws: bool,
    pub pad_gradient: Option<(Color32, Color32)>,
    pub dark_mode: bool,
    pub bg: Color32,
    pub bg2: Color32,
    pub line: Color32,
    pub text: Color32,
    pub dim: Color32,
    pub accent: Color32,
    pub accent_soft: Color32,
    pub on_accent: Color32,
    pub hover: Color32,
    pub keycap_bg: Color32,
    pub sector_fill: Color32,
    pub sector_line: Color32,
    pub sector_track: Color32,
    pub wheel_disc: Color32,
    pub sector_selected_text: Color32,
    pub sector_selected_opacity: f32,
    pub list_bg: Color32,
    pub list_line: Color32,
    pub row_bg: Color32,
    pub row_line: Color32,
    pub row_hover: Color32,
    pub command_bg: Color32,
    pub command_text: Color32,
    pub success: Color32,
    pub warning: Color32,
    pub error: Color32,
    pub danger: Color32,
    pub wheel_action_hover: Color32,
    pub segment_shadow: Color32,
    pub popup_shadow: Color32,
    pub card_shadow: Color32,
    pub badge_shadow: Color32,
    widget_hover: Color32,
    widget_line: Color32,
}

pub(super) const fn hex(rgb: u32) -> Color32 {
    Color32::from_rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
}

const LIGHT: Palette = Palette {
    skin: Skin::Flat,
    corner_screws: false,
    pad_gradient: None,
    dark_mode: false,
    bg: hex(0xF5F6F8),
    bg2: Color32::WHITE,
    line: hex(0xDFE2E9),
    text: hex(0x14151A),
    dim: hex(0x707582),
    accent: ACCENT_LIGHT,
    accent_soft: ACCENT_SOFT_LIGHT,
    on_accent: ON_ACCENT,
    hover: hex(0xECEEF2),
    keycap_bg: hex(0xECEEF2),
    sector_fill: hex(0xFFFFFF),
    sector_line: hex(0xD9DDE3),
    sector_track: hex(0xECEEF2),
    wheel_disc: hex(0xF5F6F8),
    sector_selected_text: hex(0x0B7A70),
    sector_selected_opacity: 0.10,
    list_bg: hex(0xF3EFEA),
    list_line: hex(0xDED7D0),
    row_bg: hex(0xFFFFFF),
    row_line: hex(0xE2DBD3),
    row_hover: hex(0xFBF9F6),
    command_bg: hex(0x2A2E36),
    command_text: hex(0xF2F4F8),
    success: Color32::from_rgb(36, 148, 82),
    warning: hex(0x796300),
    error: Color32::from_rgb(215, 58, 50),
    danger: Color32::from_rgb(220, 62, 54),
    wheel_action_hover: hex(0x076D64),
    segment_shadow: Color32::from_black_alpha(20),
    popup_shadow: Color32::from_black_alpha(32),
    card_shadow: Color32::from_black_alpha(38),
    badge_shadow: Color32::BLACK,
    widget_hover: Color32::from_rgb(225, 228, 235),
    widget_line: hex(0xDFE2E9),
};

const DARK_SHADOW: Color32 = Color32::from_black_alpha(90);
const DARK: Palette = Palette {
    skin: Skin::Flat,
    corner_screws: false,
    pad_gradient: None,
    dark_mode: true,
    bg: hex(0x1C1D21),
    bg2: hex(0x26272C),
    line: hex(0x34363D),
    text: hex(0xECEDF0),
    dim: hex(0x9A9EAA),
    accent: ACCENT_DARK,
    accent_soft: ACCENT_SOFT_DARK,
    on_accent: ON_ACCENT,
    hover: hex(0x2C2E34),
    keycap_bg: hex(0x2C2E34),
    sector_fill: hex(0x1C1F26),
    sector_line: hex(0x3A3F4A),
    sector_track: hex(0x2A2E36),
    wheel_disc: hex(0x1A1D23),
    sector_selected_text: hex(0x9FE9E0),
    sector_selected_opacity: 0.14,
    list_bg: hex(0x1C1D21),
    list_line: hex(0x34363D),
    row_bg: hex(0x2B2D33),
    row_line: hex(0x3C3F47),
    row_hover: hex(0x32353C),
    command_bg: hex(0x121316),
    command_text: hex(0xECEDF0),
    success: hex(0x65C78E),
    warning: hex(0xE4CB5D),
    error: hex(0xFF827B),
    danger: hex(0xBD3B35),
    wheel_action_hover: ACCENT_DARK,
    segment_shadow: DARK_SHADOW,
    popup_shadow: DARK_SHADOW,
    card_shadow: DARK_SHADOW,
    badge_shadow: DARK_SHADOW,
    widget_hover: hex(0x2C2E34),
    widget_line: hex(0x474A52),
};

const fn soft_accent(accent: Color32, opacity: u8) -> Color32 {
    // Match Color32::gamma_multiply_u8, which is not const in egui 0.31.
    const fn channel(value: u8, opacity: u8) -> u8 {
        ((value as u16 * opacity as u16 + 127) / 255) as u8
    }

    Color32::from_rgba_premultiplied(
        channel(accent.r(), opacity),
        channel(accent.g(), opacity),
        channel(accent.b(), opacity),
        opacity,
    )
}

const MACHINED: Palette = {
    let accent = hex(0xFF7A1A);
    Palette {
        skin: Skin::Machined,
        corner_screws: true,
        bg: hex(0x1D2026),
        bg2: hex(0x262A31),
        line: hex(0x3A3F48),
        text: hex(0xECEAE6),
        dim: hex(0x9C9A94),
        accent,
        accent_soft: soft_accent(accent, 46),
        on_accent: hex(0x1C0D02),
        sector_fill: hex(0x23272E),
        sector_line: TRANSPARENT,
        sector_track: hex(0x242830),
        wheel_disc: hex(0x15171B),
        sector_selected_text: hex(0xFFB880),
        list_bg: hex(0x23262C),
        row_bg: hex(0x2B2F36),
        hover: hex(0x343941),
        command_bg: hex(0x14161A),
        sector_selected_opacity: 0.0,
        keycap_bg: hex(0x343941),
        list_line: hex(0x3A3F48),
        row_line: hex(0x3A3F48),
        row_hover: hex(0x343941),
        widget_hover: hex(0x343941),
        widget_line: hex(0x3A3F48),
        command_text: hex(0xECEAE6),
        wheel_action_hover: accent,
        ..DARK
    }
};

const BOLTED: Palette = {
    let accent = hex(0xF56A1C);
    let on_accent = hex(0x1A0B02);
    Palette {
        skin: Skin::Bolted,
        corner_screws: true,
        bg: hex(0x1A1B1E),
        bg2: hex(0x2A2B2F),
        line: hex(0x44464C),
        text: hex(0xE9E1D0),
        dim: hex(0xA39D90),
        accent,
        accent_soft: soft_accent(accent, 46),
        on_accent,
        sector_fill: hex(0x3A3B40),
        sector_line: hex(0x44464C),
        sector_track: hex(0x121316),
        wheel_disc: hex(0x0C0F12),
        sector_selected_text: on_accent,
        list_bg: hex(0x26272B),
        row_bg: hex(0x303136),
        hover: hex(0x3A3B40),
        command_bg: hex(0x121316),
        sector_selected_opacity: 1.0,
        keycap_bg: hex(0x3A3B40),
        list_line: hex(0x44464C),
        row_line: hex(0x44464C),
        row_hover: hex(0x3A3B40),
        widget_hover: hex(0x3A3B40),
        widget_line: hex(0x44464C),
        command_text: hex(0xE9E1D0),
        wheel_action_hover: accent,
        ..DARK
    }
};

const NEON: Palette = {
    let accent = hex(0x26E6EB);
    Palette {
        skin: Skin::Neon,
        bg: hex(0x10131A),
        bg2: hex(0x181C25),
        line: hex(0x2A303D),
        text: hex(0xDCE1EA),
        dim: hex(0x8C94A6),
        accent,
        accent_soft: soft_accent(accent, 46),
        on_accent: hex(0x04191A),
        sector_fill: hex(0x1A1E28),
        sector_line: hex(0x2E3544),
        sector_track: hex(0x212634),
        wheel_disc: hex(0x141821),
        sector_selected_text: hex(0xA2F8FA),
        list_bg: hex(0x161A22),
        row_bg: hex(0x1E2330),
        hover: hex(0x262C39),
        command_bg: hex(0x0D1016),
        sector_selected_opacity: 0.15,
        keycap_bg: hex(0x262C39),
        list_line: hex(0x2A303D),
        row_line: hex(0x2A303D),
        row_hover: hex(0x262C39),
        widget_hover: hex(0x262C39),
        widget_line: hex(0x2A303D),
        command_text: hex(0xDCE1EA),
        wheel_action_hover: accent,
        ..DARK
    }
};

const GLASS: Palette = {
    let accent = hex(0x63F2CB);
    let on_accent = hex(0x04231B);
    Palette {
        skin: Skin::Glass,
        bg: hex(0x485062),
        bg2: hex(0x566073),
        line: hex(0x7A8396),
        text: hex(0xF4F6FA),
        dim: hex(0xC9CED8),
        accent,
        accent_soft: soft_accent(accent, 46),
        on_accent,
        sector_fill: hex(0x5A6377),
        sector_line: hex(0x7A8396),
        sector_track: hex(0x535C70),
        wheel_disc: hex(0x646D80),
        sector_selected_text: on_accent,
        list_bg: hex(0x4F576A),
        // Darken the reference row to preserve 7:1 text contrast.
        row_bg: hex(0x4B5468),
        hover: hex(0x555F73),
        command_bg: hex(0x373F50),
        sector_selected_opacity: 0.85,
        keycap_bg: hex(0x555F73),
        list_line: hex(0x7A8396),
        row_line: hex(0x7A8396),
        row_hover: hex(0x555F73),
        widget_hover: hex(0x555F73),
        widget_line: hex(0x7A8396),
        command_text: hex(0xF4F6FA),
        wheel_action_hover: accent,
        ..DARK
    }
};

const CLOUD: Palette = {
    let accent = hex(0x007AFF);
    Palette {
        skin: Skin::Flat,
        bg: hex(0xF2F2F7),
        bg2: hex(0xFFFFFF),
        line: hex(0xD8D8DE),
        text: hex(0x1C1C1E),
        dim: hex(0x6C6C70),
        accent,
        accent_soft: soft_accent(accent, 30),
        on_accent: hex(0xFFFFFF),
        sector_fill: hex(0xFFFFFF),
        sector_line: hex(0xD8D8DE),
        sector_track: hex(0xE5E5EA),
        wheel_disc: hex(0xF2F2F7),
        sector_selected_text: hex(0x004FA8),
        list_bg: hex(0xF2F2F7),
        row_bg: hex(0xFFFFFF),
        hover: hex(0xE5E5EA),
        command_bg: hex(0x2C2C2E),
        sector_selected_opacity: 0.10,
        keycap_bg: hex(0xE5E5EA),
        list_line: hex(0xD8D8DE),
        row_line: hex(0xD8D8DE),
        row_hover: hex(0xF2F2F7),
        widget_hover: hex(0xE5E5EA),
        widget_line: hex(0xD8D8DE),
        wheel_action_hover: hex(0x004FA8),
        ..LIGHT
    }
};

const LAVENDER: Palette = {
    let accent = hex(0xAF52DE);
    Palette {
        skin: Skin::Flat,
        bg: hex(0xF5F2FA),
        bg2: hex(0xFFFFFF),
        line: hex(0xE0D8EC),
        text: hex(0x1E1A24),
        dim: hex(0x6E6678),
        accent,
        accent_soft: soft_accent(accent, 30),
        on_accent: hex(0xFFFFFF),
        sector_fill: hex(0xFFFFFF),
        sector_line: hex(0xE0D8EC),
        sector_track: hex(0xEEE7F5),
        wheel_disc: hex(0xF5F2FA),
        sector_selected_text: hex(0x73279C),
        list_bg: hex(0xF1ECF7),
        row_bg: hex(0xFFFFFF),
        hover: hex(0xEEE7F5),
        command_bg: hex(0x2B2633),
        sector_selected_opacity: 0.10,
        keycap_bg: hex(0xEEE7F5),
        list_line: hex(0xE0D8EC),
        row_line: hex(0xE0D8EC),
        row_hover: hex(0xF5F2FA),
        widget_hover: hex(0xEEE7F5),
        widget_line: hex(0xE0D8EC),
        wheel_action_hover: hex(0x73279C),
        ..LIGHT
    }
};

const MIDNIGHT: Palette = {
    let accent = hex(0x0A84FF);
    Palette {
        skin: Skin::Flat,
        bg: hex(0x1C1C1E),
        bg2: hex(0x2C2C2E),
        line: hex(0x3A3A3C),
        text: hex(0xF2F2F7),
        dim: hex(0x98989F),
        accent,
        accent_soft: soft_accent(accent, 46),
        on_accent: hex(0xFFFFFF),
        sector_fill: hex(0x232325),
        sector_line: hex(0x3A3A3C),
        sector_track: hex(0x2C2C2E),
        wheel_disc: hex(0x18181A),
        sector_selected_text: hex(0x8AC4FF),
        list_bg: hex(0x1C1C1E),
        row_bg: hex(0x2C2C2E),
        hover: hex(0x343436),
        command_bg: hex(0x121214),
        sector_selected_opacity: 0.14,
        keycap_bg: hex(0x343436),
        list_line: hex(0x3A3A3C),
        row_line: hex(0x3A3A3C),
        row_hover: hex(0x343436),
        widget_hover: hex(0x343436),
        widget_line: hex(0x3A3A3C),
        command_text: hex(0xF2F2F7),
        wheel_action_hover: accent,
        ..DARK
    }
};

const PORCELAIN: Palette = {
    let accent = hex(0xFF5A1F);
    let on_accent = Color32::WHITE;
    let line = hex(0xE2E4EA);
    let hover = hex(0xECEEF2);
    Palette {
        skin: Skin::Porcelain,
        bg: hex(0xF3F4F7),
        bg2: Color32::WHITE,
        line,
        text: hex(0x111214),
        dim: hex(0x6B6F7A),
        accent,
        accent_soft: soft_accent(accent, 30),
        on_accent,
        hover,
        keycap_bg: hover,
        sector_fill: hex(0xFAFAFB),
        sector_line: TRANSPARENT,
        sector_track: hex(0xEEEFF2),
        wheel_disc: hex(0xECEDF1),
        sector_selected_text: on_accent,
        sector_selected_opacity: 1.0,
        list_bg: hex(0xF7F8FA),
        list_line: line,
        row_bg: Color32::WHITE,
        row_line: line,
        row_hover: hover,
        command_bg: hex(0xECEEF2),
        command_text: hex(0x15161A),
        wheel_action_hover: accent,
        widget_hover: hover,
        widget_line: line,
        ..LIGHT
    }
};

const AMBER: Palette = {
    let accent = hex(0xFF8A1F);
    let on_accent = hex(0x1F0F00);
    let line = hex(0x3D3428);
    let hover = hex(0x362E23);
    Palette {
        skin: Skin::Pads,
        corner_screws: true,
        bg: hex(0x1E1A15),
        bg2: hex(0x28231C),
        line,
        text: hex(0xF0E2C8),
        dim: hex(0xA8977A),
        accent,
        accent_soft: soft_accent(accent, 46),
        on_accent,
        hover,
        keycap_bg: hover,
        sector_fill: hex(0x2E2820),
        sector_line: TRANSPARENT,
        sector_track: hex(0x17140F),
        wheel_disc: hex(0x16130F),
        sector_selected_text: on_accent,
        sector_selected_opacity: 1.0,
        list_bg: hex(0x241F18),
        list_line: line,
        row_bg: hex(0x2C261E),
        row_line: line,
        row_hover: hover,
        command_bg: hex(0x15120E),
        command_text: hex(0xF5C26B),
        wheel_action_hover: accent,
        widget_hover: hover,
        widget_line: line,
        ..DARK
    }
};

const FROST: Palette = {
    let accent = hex(0x7FD4E8);
    let on_accent = hex(0x0B2530);
    let line = hex(0x4A5568);
    let hover = hex(0x424D60);
    Palette {
        skin: Skin::Pads,
        bg: hex(0x2B3340),
        bg2: hex(0x333C4B),
        line,
        text: hex(0xECEFF4),
        dim: hex(0xA9B4C6),
        accent,
        accent_soft: soft_accent(accent, 46),
        on_accent,
        hover,
        keycap_bg: hover,
        sector_fill: hex(0x3A4456),
        sector_line: TRANSPARENT,
        sector_track: hex(0x242C38),
        wheel_disc: hex(0x232A35),
        sector_selected_text: on_accent,
        sector_selected_opacity: 1.0,
        list_bg: hex(0x2F3745),
        list_line: line,
        row_bg: hex(0x384152),
        row_line: line,
        row_hover: hover,
        command_bg: hex(0x202732),
        command_text: hex(0x88C0D0),
        wheel_action_hover: accent,
        widget_hover: hover,
        widget_line: line,
        ..DARK
    }
};

const VIOLET: Palette = {
    let accent = hex(0xB565F2);
    let on_accent = Color32::WHITE;
    let line = hex(0x3A3350);
    let hover = hex(0x342D45);
    Palette {
        skin: Skin::Pads,
        corner_screws: true,
        pad_gradient: Some((hex(0x9B5CF6), hex(0xF25CC0))),
        bg: hex(0x1C1826),
        bg2: hex(0x241F31),
        line,
        text: hex(0xF0ECFA),
        dim: hex(0xA59CBD),
        accent,
        accent_soft: soft_accent(accent, 46),
        on_accent,
        hover,
        keycap_bg: hover,
        sector_fill: hex(0x2A2438),
        sector_line: TRANSPARENT,
        sector_track: hex(0x171320),
        wheel_disc: hex(0x161320),
        sector_selected_text: on_accent,
        sector_selected_opacity: 1.0,
        list_bg: hex(0x201B2C),
        list_line: line,
        row_bg: hex(0x2A2438),
        row_line: line,
        row_hover: hover,
        command_bg: hex(0x120F1A),
        command_text: hex(0x7EF29A),
        wheel_action_hover: accent,
        widget_hover: hover,
        widget_line: line,
        ..DARK
    }
};

const WATERMELON: Palette = {
    let accent = hex(0xEE3F58);
    let on_accent = Color32::WHITE;
    let line = hex(0xF4D9DC);
    let hover = hex(0xFFF0F1);
    Palette {
        skin: Skin::Watermelon,
        bg: hex(0xFFF6F5),
        bg2: Color32::WHITE,
        line,
        text: hex(0x2A1215),
        dim: hex(0x7A5A5E),
        accent,
        accent_soft: soft_accent(accent, 30),
        on_accent,
        hover,
        keycap_bg: hover,
        sector_fill: hex(0xFFE1E5),
        sector_line: TRANSPARENT,
        sector_track: Color32::WHITE,
        wheel_disc: hex(0xF3FBEA),
        sector_selected_text: on_accent,
        sector_selected_opacity: 1.0,
        list_bg: hex(0xFFF0F1),
        list_line: line,
        row_bg: Color32::WHITE,
        row_line: line,
        row_hover: hover,
        command_bg: hex(0x2A1215),
        command_text: hex(0xFFF6F5),
        wheel_action_hover: accent,
        widget_hover: hover,
        widget_line: line,
        ..LIGHT
    }
};

const MANDARIN: Palette = {
    let accent = hex(0xFF8A1F);
    let on_accent = hex(0x2B1300);
    let line = hex(0xF6DEBE);
    let hover = hex(0xFFF0DC);
    Palette {
        skin: Skin::Mandarin,
        bg: hex(0xFFF8EF),
        bg2: Color32::WHITE,
        line,
        text: hex(0x2B1A0E),
        dim: hex(0x7A644F),
        accent,
        accent_soft: soft_accent(accent, 30),
        on_accent,
        hover,
        keycap_bg: hover,
        sector_fill: hex(0xFFE0B8),
        sector_line: TRANSPARENT,
        sector_track: hex(0xFFF3DF),
        wheel_disc: hex(0xFFF3DF),
        sector_selected_text: on_accent,
        sector_selected_opacity: 1.0,
        list_bg: hex(0xFFF3E4),
        list_line: line,
        row_bg: Color32::WHITE,
        row_line: line,
        row_hover: hover,
        command_bg: hex(0x2B1A0E),
        command_text: hex(0xFFF8EF),
        wheel_action_hover: accent,
        widget_hover: hover,
        widget_line: line,
        ..LIGHT
    }
};

const ACTIVE_THEME: &str = "copywheel_theme";

fn custom_palette(theme: Theme) -> Option<&'static Palette> {
    Some(match theme {
        Theme::System | Theme::Light | Theme::Dark => return None,
        Theme::Machined => &MACHINED,
        Theme::Bolted => &BOLTED,
        Theme::Neon => &NEON,
        Theme::Glass => &GLASS,
        Theme::Cloud => &CLOUD,
        Theme::Lavender => &LAVENDER,
        Theme::Midnight => &MIDNIGHT,
        Theme::Porcelain => &PORCELAIN,
        Theme::Amber => &AMBER,
        Theme::Frost => &FROST,
        Theme::Violet => &VIOLET,
        Theme::Watermelon => &WATERMELON,
        Theme::Mandarin => &MANDARIN,
    })
}

pub(super) fn palette(ctx: &egui::Context) -> &'static Palette {
    let theme = ctx.data(|data| data.get_temp::<Theme>(egui::Id::new(ACTIVE_THEME)));
    theme
        .and_then(custom_palette)
        .unwrap_or_else(|| match ctx.theme() {
            egui::Theme::Light => &LIGHT,
            egui::Theme::Dark => &DARK,
        })
}

pub(super) fn apply(ctx: &egui::Context, theme: Theme) {
    let id = egui::Id::new(ACTIVE_THEME);
    let previous = ctx.data(|data| data.get_temp::<Theme>(id));
    if previous == Some(theme) {
        return;
    }
    ctx.data_mut(|data| data.insert_temp(id, theme));

    if let Some(colors) = custom_palette(theme) {
        let mode = if colors.dark_mode {
            egui::Theme::Dark
        } else {
            egui::Theme::Light
        };
        ctx.set_theme(mode);
        ctx.style_mut_of(mode, |style| style.visuals = colors.visuals());
    } else {
        if previous.and_then(custom_palette).is_some() {
            setup_visuals(ctx);
        }
        ctx.set_theme(match theme {
            Theme::System => egui::ThemePreference::System,
            Theme::Light => egui::ThemePreference::Light,
            Theme::Dark => egui::ThemePreference::Dark,
            _ => unreachable!("custom themes have a fixed palette"),
        });
    }
}

impl Palette {
    pub(super) fn wheel_selection(&self, opacity: f32) -> Color32 {
        self.accent_soft.gamma_multiply(opacity)
    }

    fn visuals(&self) -> egui::Visuals {
        // Preserve egui's existing light widget states.
        let mut visuals = if self.dark_mode {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        visuals.panel_fill = self.bg;
        visuals.window_fill = self.bg2;
        visuals.window_stroke = Stroke::new(1.0_f32, self.line);
        visuals.window_corner_radius = CornerRadius::same(14);
        visuals.extreme_bg_color = self.bg2;
        visuals.widgets.inactive.bg_fill = self.hover;
        visuals.widgets.inactive.weak_bg_fill = self.hover;
        visuals.widgets.inactive.corner_radius = CornerRadius::same(8);
        visuals.widgets.hovered.weak_bg_fill = self.widget_hover;
        visuals.widgets.hovered.corner_radius = CornerRadius::same(8);
        visuals.widgets.active.corner_radius = CornerRadius::same(8);
        visuals.selection.bg_fill = self.accent_soft;
        visuals.selection.stroke = Stroke::new(1.0_f32, self.accent);
        visuals.override_text_color = Some(self.text);

        if self.dark_mode {
            let widgets = &mut visuals.widgets;
            widgets.noninteractive.bg_fill = self.bg;
            widgets.noninteractive.weak_bg_fill = self.bg;
            widgets.noninteractive.bg_stroke.color = self.line;
            widgets.noninteractive.fg_stroke.color = self.dim;
            widgets.inactive.bg_stroke = Stroke::new(1.0_f32, self.widget_line);
            widgets.inactive.fg_stroke.color = self.dim;
            widgets.hovered.bg_fill = self.hover;
            widgets.hovered.bg_stroke.color = self.dim;
            widgets.hovered.fg_stroke.color = self.text;
            widgets.active.bg_fill = self.hover;
            widgets.active.weak_bg_fill = self.hover;
            widgets.active.bg_stroke.color = self.accent;
            widgets.active.fg_stroke.color = self.text;
            widgets.open.bg_fill = self.bg2;
            widgets.open.weak_bg_fill = self.hover;
            widgets.open.bg_stroke.color = self.line;
            widgets.open.fg_stroke.color = self.text;
            visuals.hyperlink_color = self.accent;
            visuals.faint_bg_color = self.hover;
            visuals.code_bg_color = self.command_bg;
            visuals.warn_fg_color = self.warning;
            visuals.error_fg_color = self.error;
            visuals.text_cursor.stroke.color = self.accent;
            visuals.window_shadow.color = DARK_SHADOW;
            visuals.popup_shadow.color = DARK_SHADOW;
        }
        visuals
    }
}

pub(super) fn setup_visuals(ctx: &egui::Context) {
    ctx.style_mut_of(egui::Theme::Light, |style| style.visuals = LIGHT.visuals());
    ctx.style_mut_of(egui::Theme::Dark, |style| {
        style.visuals = DARK.visuals();
        style.spacing.scroll.foreground_color = true;
    });
    ctx.options_mut(|options| options.fallback_theme = egui::Theme::Light);
}

pub(super) fn with_alpha(c: Color32, a: f32) -> Color32 {
    let [r, g, b, a0] = c.to_srgba_unmultiplied();
    Color32::from_rgba_unmultiplied(r, g, b, (a0 as f32 * a.clamp(0.0, 1.0)) as u8)
}

pub(super) fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t) as u8;
    Color32::from_rgb(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn palettes() -> impl Iterator<Item = &'static Palette> {
        [&LIGHT, &DARK]
            .into_iter()
            .chain(Theme::ALL.into_iter().filter_map(custom_palette))
    }

    #[test]
    fn wheel_selection_uses_the_shared_soft_accent() {
        for colors in palettes() {
            let opacity = if colors.dark_mode { 46 } else { 30 };
            let expected = colors.accent.gamma_multiply_u8(opacity);
            assert_eq!(colors.accent_soft, expected);
            assert_eq!(colors.wheel_selection(1.0), expected);
        }
    }

    #[test]
    fn palettes_meet_text_contrast_requirements() {
        fn luminance(color: Color32) -> f64 {
            let linear = |value| {
                let channel = f64::from(value) / 255.0;
                if channel <= 0.04045 {
                    channel / 12.92
                } else {
                    ((channel + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * linear(color.r()) + 0.7152 * linear(color.g()) + 0.0722 * linear(color.b())
        }
        for colors in palettes() {
            for (fg, bg, minimum) in [
                (colors.text, colors.bg, 7.0),
                (colors.text, colors.row_bg, 7.0),
                (colors.dim, colors.bg, 3.0),
            ] {
                let (a, b) = (luminance(fg), luminance(bg));
                let contrast = (a.max(b) + 0.05) / (a.min(b) + 0.05);
                assert!(contrast >= minimum, "{fg:?} vs {bg:?}: {contrast:.2}");
            }
        }
    }

    #[test]
    fn system_theme_updates_palette_and_visuals_between_frames() {
        let ctx = egui::Context::default();
        setup_visuals(&ctx);
        for (preference, system, dark) in [
            (Theme::System, egui::Theme::Light, false),
            (Theme::System, egui::Theme::Dark, true),
            (Theme::Light, egui::Theme::Dark, false),
            (Theme::Dark, egui::Theme::Light, true),
            (Theme::System, egui::Theme::Light, false),
        ] {
            let input = egui::RawInput {
                system_theme: Some(system),
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| {
                apply(ctx, preference);
                assert_eq!(palette(ctx).dark_mode, dark);
                let style = ctx.style();
                assert_eq!(style.visuals.dark_mode, dark);
                assert_eq!(style.visuals.panel_fill, palette(ctx).bg);
            });
        }
    }

    #[test]
    fn custom_palettes_install_and_restore_visuals() {
        let ctx = egui::Context::default();
        setup_visuals(&ctx);
        for theme in Theme::ALL {
            if let Some(colors) = custom_palette(theme) {
                let _ = ctx.run(egui::RawInput::default(), |ctx| {
                    apply(ctx, theme);
                    assert_eq!(palette(ctx).accent, colors.accent);
                    assert_eq!(ctx.style().visuals.dark_mode, colors.dark_mode);
                    assert_eq!(ctx.style().visuals.panel_fill, colors.bg);
                });
            }
        }
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            apply(ctx, Theme::System);
            assert_eq!(
                ctx.style_of(egui::Theme::Light).visuals.panel_fill,
                LIGHT.bg
            );
            assert_eq!(ctx.style_of(egui::Theme::Dark).visuals.panel_fill, DARK.bg);
        });
    }
}

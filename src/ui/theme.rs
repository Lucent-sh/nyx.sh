use ratatui::style::{Color, Modifier, Style};

pub const BG: Color = Color::Rgb(10, 10, 15);
pub const BG_PANEL: Color = Color::Rgb(16, 16, 24);
pub const BG_SELECTED: Color = Color::Rgb(28, 24, 48);
pub const ACCENT: Color = Color::Rgb(120, 60, 240);
pub const ACCENT_DIM: Color = Color::Rgb(70, 35, 140);
pub const CYAN: Color = Color::Rgb(0, 200, 220);
pub const AMBER: Color = Color::Rgb(255, 185, 0);
pub const RED: Color = Color::Rgb(220, 50, 50);
pub const GREEN: Color = Color::Rgb(50, 220, 120);
pub const TEXT_PRI: Color = Color::Rgb(230, 225, 255);
pub const TEXT_SEC: Color = Color::Rgb(130, 125, 160);
pub const TEXT_DIM: Color = Color::Rgb(65, 62, 85);
pub const BORDER: Color = Color::Rgb(45, 40, 70);
pub const BORDER_HI: Color = Color::Rgb(120, 60, 240);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeName {
    Dark,
    Light,
    Nord,
    Gruvbox,
}

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub bg: Color,
    pub bg_panel: Color,
    pub bg_selected: Color,
    pub accent: Color,
    pub accent_dim: Color,
    pub cyan: Color,
    pub amber: Color,
    pub red: Color,
    pub green: Color,
    pub text_primary: Color,
    pub text_secondary: Color,
    pub text_dim: Color,
    pub border: Color,
    pub border_highlight: Color,
}

impl ThemeName {
    pub fn parse(value: &str) -> Self {
        match value {
            "light" => Self::Light,
            "nord" => Self::Nord,
            "gruvbox" => Self::Gruvbox,
            _ => Self::Dark,
        }
    }
}

pub fn palette(theme: ThemeName) -> Palette {
    match theme {
        ThemeName::Dark => Palette {
            bg: BG,
            bg_panel: BG_PANEL,
            bg_selected: BG_SELECTED,
            accent: ACCENT,
            accent_dim: ACCENT_DIM,
            cyan: CYAN,
            amber: AMBER,
            red: RED,
            green: GREEN,
            text_primary: TEXT_PRI,
            text_secondary: TEXT_SEC,
            text_dim: TEXT_DIM,
            border: BORDER,
            border_highlight: BORDER_HI,
        },
        ThemeName::Light => Palette {
            bg: Color::Rgb(248, 248, 252),
            bg_panel: Color::Rgb(238, 240, 247),
            bg_selected: Color::Rgb(225, 218, 248),
            accent: Color::Rgb(93, 58, 190),
            accent_dim: Color::Rgb(174, 155, 226),
            cyan: Color::Rgb(0, 122, 145),
            amber: Color::Rgb(170, 112, 0),
            red: Color::Rgb(185, 45, 45),
            green: Color::Rgb(20, 135, 78),
            text_primary: Color::Rgb(22, 22, 32),
            text_secondary: Color::Rgb(80, 78, 100),
            text_dim: Color::Rgb(142, 140, 160),
            border: Color::Rgb(196, 194, 212),
            border_highlight: Color::Rgb(93, 58, 190),
        },
        ThemeName::Nord => Palette {
            bg: Color::Rgb(36, 41, 51),
            bg_panel: Color::Rgb(46, 52, 64),
            bg_selected: Color::Rgb(59, 66, 82),
            accent: Color::Rgb(180, 142, 173),
            accent_dim: Color::Rgb(129, 161, 193),
            cyan: Color::Rgb(136, 192, 208),
            amber: Color::Rgb(235, 203, 139),
            red: Color::Rgb(191, 97, 106),
            green: Color::Rgb(163, 190, 140),
            text_primary: Color::Rgb(236, 239, 244),
            text_secondary: Color::Rgb(216, 222, 233),
            text_dim: Color::Rgb(129, 161, 193),
            border: Color::Rgb(76, 86, 106),
            border_highlight: Color::Rgb(180, 142, 173),
        },
        ThemeName::Gruvbox => Palette {
            bg: Color::Rgb(29, 32, 33),
            bg_panel: Color::Rgb(40, 40, 40),
            bg_selected: Color::Rgb(60, 56, 54),
            accent: Color::Rgb(177, 98, 134),
            accent_dim: Color::Rgb(131, 94, 130),
            cyan: Color::Rgb(104, 157, 106),
            amber: Color::Rgb(250, 189, 47),
            red: Color::Rgb(204, 36, 29),
            green: Color::Rgb(184, 187, 38),
            text_primary: Color::Rgb(251, 241, 199),
            text_secondary: Color::Rgb(213, 196, 161),
            text_dim: Color::Rgb(146, 131, 116),
            border: Color::Rgb(80, 73, 69),
            border_highlight: Color::Rgb(177, 98, 134),
        },
    }
}

pub fn base_style(palette: Palette) -> Style {
    Style::default().fg(palette.text_primary).bg(palette.bg)
}

pub fn selected_style(palette: Palette) -> Style {
    Style::default()
        .fg(palette.text_primary)
        .bg(palette.bg_selected)
        .add_modifier(Modifier::BOLD)
}

pub fn accent_style(palette: Palette) -> Style {
    Style::default().fg(palette.accent).add_modifier(Modifier::BOLD)
}

pub fn dim_style(palette: Palette) -> Style {
    Style::default().fg(palette.text_dim)
}

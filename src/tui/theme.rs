use ratatui::style::{Color, Modifier, Style};

pub struct Theme;

impl Theme {
    pub const BG_DARK: Color = Color::Rgb(26, 26, 26);
    pub const BG_SECONDARY: Color = Color::Rgb(42, 42, 42);
    pub const BORDER: Color = Color::Rgb(75, 70, 70);
    pub const TEXT_PRIMARY: Color = Color::Rgb(207, 206, 205);
    pub const TEXT_SECONDARY: Color = Color::Rgb(138, 138, 138);
    pub const ACCENT: Color = Color::Rgb(241, 236, 236);
    pub const HIGHLIGHT: Color = Color::Rgb(91, 138, 245);
    pub const SUCCESS: Color = Color::Rgb(74, 222, 128);
    pub const ERROR: Color = Color::Rgb(248, 113, 113);

    pub fn default_text() -> Style {
        Style::default().fg(Self::TEXT_PRIMARY)
    }

    pub fn secondary_text() -> Style {
        Style::default().fg(Self::TEXT_SECONDARY)
    }

    pub fn accent() -> Style {
        Style::default().fg(Self::ACCENT).add_modifier(Modifier::BOLD)
    }

    pub fn highlight() -> Style {
        Style::default().fg(Self::HIGHLIGHT).add_modifier(Modifier::BOLD)
    }

    pub fn success() -> Style {
        Style::default().fg(Self::SUCCESS)
    }

    pub fn error() -> Style {
        Style::default().fg(Self::ERROR)
    }

    pub fn selected() -> Style {
        Style::default()
            .fg(Self::ACCENT)
            .bg(Self::BG_SECONDARY)
            .add_modifier(Modifier::BOLD)
    }

    pub fn border() -> Style {
        Style::default().fg(Self::BORDER)
    }

    pub fn title() -> Style {
        Style::default()
            .fg(Self::HIGHLIGHT)
            .add_modifier(Modifier::BOLD)
    }
}

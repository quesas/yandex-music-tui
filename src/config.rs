use crate::player::RepeatMode;
use crate::theme::{Decor, Theme};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Quality {
    #[default]
    Lossless,

    High,

    Medium,

    Low,
}

impl Quality {
    pub fn label(self) -> &'static str {
        match self {
            Self::Lossless => "Превосходное",
            Self::High => "Высокое",
            Self::Medium => "Среднее",
            Self::Low => "Низкое",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Lossless => Self::High,
            Self::High => Self::Medium,
            Self::Medium => Self::Low,
            Self::Low => Self::Lossless,
        }
    }

    pub fn prev(self) -> Self {
        match self {
            Self::Lossless => Self::Low,
            Self::High => Self::Lossless,
            Self::Medium => Self::High,
            Self::Low => Self::Medium,
        }
    }
}

/// Откуда брать текст песни.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum LyricsSource {
    /// Сначала Яндекс, затем LRCLIB; синхронизированный текст в приоритете.
    #[default]
    Auto,
    /// Только Яндекс Музыка.
    Yandex,
    /// Только сторонний сервис LRCLIB.
    Lrclib,
    /// Только Genius (обычный текст без таймкодов).
    Genius,
}

impl LyricsSource {
    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "Авто (Яндекс → LRCLIB)",
            Self::Yandex => "Яндекс",
            Self::Lrclib => "LRCLIB",
            Self::Genius => "Genius (без таймкодов)",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Auto => Self::Yandex,
            Self::Yandex => Self::Lrclib,
            Self::Lrclib => Self::Genius,
            Self::Genius => Self::Auto,
        }
    }

    pub fn prev(self) -> Self {
        match self {
            Self::Auto => Self::Genius,
            Self::Yandex => Self::Auto,
            Self::Lrclib => Self::Yandex,
            Self::Genius => Self::Lrclib,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub oauth_token: Option<String>,

    pub login: Option<String>,

    pub uid: Option<u64>,

    pub has_plus: bool,

    pub audio_quality: Quality,

    pub volume: u8,

    pub theme: Theme,

    /// Оформление плеера: стандартное или новогоднее.
    pub decor: Decor,

    /// Режим повтора: выключен / альбом / текущий трек.
    pub repeat: RepeatMode,

    /// Источник текста песни для правой панели.
    pub lyrics_source: LyricsSource,

    pub wave_context: Option<String>,

    pub wave_settings: HashMap<String, String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            oauth_token: None,
            login: None,
            uid: None,
            has_plus: false,
            audio_quality: Quality::default(),
            volume: 70,
            theme: Theme::default(),
            decor: Decor::default(),
            repeat: RepeatMode::default(),
            lyrics_source: LyricsSource::default(),
            wave_context: None,
            wave_settings: HashMap::new(),
        }
    }
}

impl Config {
    pub fn path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("yandex-music-tui")
            .join("config.toml")
    }

    pub fn pending_token_path() -> PathBuf {
        Self::path().with_file_name("pending_token")
    }

    pub fn store_pending_token(token: &str) -> anyhow::Result<()> {
        let path = Self::pending_token_path();
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let tmp = path.with_extension("tmp");
        std::fs::write(&tmp, token)?;
        std::fs::rename(&tmp, &path)?;
        Ok(())
    }

    pub fn take_pending_token() -> Option<String> {
        let path = Self::pending_token_path();
        let token = std::fs::read_to_string(&path).ok()?;
        let _ = std::fs::remove_file(&path);
        let token = token.trim().to_string();
        (!token.is_empty()).then_some(token)
    }

    pub fn load() -> Self {
        std::fs::read_to_string(Self::path())
            .ok()
            .and_then(|s| toml::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) -> anyhow::Result<()> {
        let path = Self::path();
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(path, toml::to_string_pretty(self)?)?;
        Ok(())
    }

    pub fn apply_account(&mut self, account: &crate::api::AccountInfo) {
        self.login = account.login.clone();
        self.uid = account.uid;
        self.has_plus = account.plus;
    }

    /// Сбрасывает персональные настройки Моей волны к стандартным.
    pub fn reset_wave_settings(&mut self) {
        self.wave_context = None;
        self.wave_settings.clear();
    }

    pub fn logout(&mut self) {
        self.oauth_token = None;
        self.login = None;
        self.uid = None;
        self.has_plus = false;
        self.reset_wave_settings();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lyrics_source_cycles_in_both_directions() {
        assert_eq!(LyricsSource::Auto.next(), LyricsSource::Yandex);
        assert_eq!(LyricsSource::Yandex.next(), LyricsSource::Lrclib);
        assert_eq!(LyricsSource::Lrclib.next(), LyricsSource::Genius);
        assert_eq!(LyricsSource::Genius.next(), LyricsSource::Auto);
        assert_eq!(LyricsSource::Auto.prev(), LyricsSource::Genius);
        assert_eq!(LyricsSource::Genius.prev(), LyricsSource::Lrclib);
        assert_eq!(LyricsSource::Lrclib.prev(), LyricsSource::Yandex);
        assert_eq!(LyricsSource::Yandex.prev(), LyricsSource::Auto);
    }

    #[test]
    fn decor_cycles_in_both_directions() {
        assert_eq!(Decor::Standard.next(), Decor::NewYear);
        assert_eq!(Decor::NewYear.next(), Decor::Standard);
        assert_eq!(Decor::Standard.prev(), Decor::NewYear);
        assert_eq!(Decor::NewYear.prev(), Decor::Standard);
    }

    #[test]
    fn config_without_decor_field_defaults_to_standard() {
        let config: Config = toml::from_str("volume = 50").unwrap();
        assert_eq!(config.decor, Decor::Standard);
        assert_eq!(config.volume, 50);
    }

    #[test]
    fn reset_wave_settings_clears_context_and_groups() {
        let mut config = Config {
            wave_context: Some("user:onyourwave".into()),
            ..Config::default()
        };
        config
            .wave_settings
            .insert("moodEnergy".into(), "energetic".into());

        config.reset_wave_settings();

        assert!(config.wave_context.is_none());
        assert!(config.wave_settings.is_empty());
    }
}

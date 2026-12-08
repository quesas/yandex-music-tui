pub mod confirm;
pub mod content;
pub mod help;
pub mod login;
pub mod lyrics;
pub mod nav;
pub mod player_bar;

use crate::app::{App, Screen};
use crate::theme::Palette;
use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph};
use unicode_width::UnicodeWidthStr;

const FLAKE: &str = "❄";

pub fn draw(f: &mut Frame, app: &mut App) {
    let palette = app.palette();
    let festive = app.config.decor.festive();
    f.render_widget(Block::new().style(palette.base()), f.area());

    let main = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Min(6),
            Constraint::Length(5),
            Constraint::Length(1),
        ])
        .split(f.area());

    draw_header(f, app, main[0]);

    let mut nav_area = None;
    let content_area = if main[1].width >= 68 {
        let nav_width = (main[1].width / 4).clamp(20, 28);
        let columns = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Length(nav_width), Constraint::Min(20)])
            .split(main[1]);
        nav::draw(f, app, columns[0]);
        nav_area = Some(columns[0]);
        columns[1]
    } else {
        main[1]
    };

    if app.screen == Screen::Login {
        login::draw(f, app, content_area);
    } else {
        content::draw(f, app, content_area);
    }
    if festive {
        if let Some(nav) = nav_area {
            garland(f, palette, nav, app.decor_phase, "─");
            ornament(f, palette, nav, app.decor_phase + 1, "─");
        }
        if app.screen != Screen::Login {
            garland(f, palette, content_area, app.decor_phase, "─");
        }
    }
    player_bar::draw(f, app, main[2]);
    draw_status(f, app, main[3]);

    if app.show_help {
        help::draw(f, app);
    }
    if app.confirm.is_some() {
        confirm::draw(f, app);
    }
}

pub fn garland(f: &mut Frame, p: Palette, area: Rect, phase: u32, fill: &'static str) {
    if area.height < 2 || area.width < 6 {
        return;
    }
    let width = area.width - 2;
    let row = Rect::new(area.x + 1, area.y + area.height - 1, width, 1);
    let spans = garland_cells(p, phase, width, fill);
    f.render_widget(Paragraph::new(Line::from(spans)), row);
}

pub fn garland_cells(p: Palette, phase: u32, width: u16, fill: &'static str) -> Vec<Span<'static>> {
    let lamps = [p.warning, p.like, p.tag_playlist, p.accent, p.tag_artist];
    (0..width)
        .map(|i| {
            let step = i as u32 + phase;
            if step.is_multiple_of(3) {
                let color = lamps[(step as usize / 3) % lamps.len()];
                Span::styled(FLAKE, Style::new().fg(color).bg(p.bg))
            } else {
                Span::styled(fill, Style::new().fg(p.border).bg(p.bg))
            }
        })
        .collect()
}

pub fn ornament(f: &mut Frame, p: Palette, area: Rect, phase: u32, fill: &'static str) {
    if area.height < 2 || area.width < 24 {
        return;
    }
    let width = 12;
    let row = Rect::new(area.x + area.width - 1 - width, area.y, width, 1);
    let spans = garland_cells(p, phase, width, fill);
    f.render_widget(Paragraph::new(Line::from(spans)), row);
}

pub fn pulse(p: Palette, phase: u32) -> Color {
    let colors = [p.accent, p.warning, p.like, p.tag_artist, p.tag_playlist];
    colors[(phase as usize / 2) % colors.len()]
}

pub fn days_until_new_year() -> i64 {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let today = secs.div_euclid(86_400);
    let (year, _, _) = civil_from_days(today);
    (days_from_civil(year + 1, 1, 1) - today).max(0)
}

pub fn plural_days(days: i64) -> &'static str {
    let tail = days.rem_euclid(100);
    if (11..=14).contains(&tail) {
        return "дней";
    }
    match days.rem_euclid(10) {
        1 => "день",
        2..=4 => "дня",
        _ => "дней",
    }
}

fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    (
        if month <= 2 { year + 1 } else { year },
        month as u32,
        day as u32,
    )
}

fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let yoe = year - era * 400;
    let mp = (month as i64 + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn draw_header(f: &mut Frame, app: &App, area: ratatui::prelude::Rect) {
    let palette = app.palette();
    let account = app.account.clone().unwrap_or_default();

    let mut spans = Vec::new();
    if app.config.decor.festive() {
        spans.push(Span::styled(
            " ❄",
            Style::new()
                .fg(pulse(palette, app.decor_phase))
                .add_modifier(Modifier::BOLD),
        ));
    }
    spans.push(Span::styled(
        " Яндекс Музыка",
        Style::new().fg(palette.accent).add_modifier(Modifier::BOLD),
    ));
    spans.push(Span::styled(
        format!("  ·  {}", screen_name(app.screen)),
        Style::new().fg(palette.fg),
    ));

    if area.width >= 72 {
        spans.push(Span::styled(
            format!(
                "   {} · Плюс: {} · {} · {}%",
                account.nickname,
                if account.plus { "да" } else { "нет" },
                app.config.audio_quality.label(),
                app.player.engine.volume
            ),
            Style::new().fg(palette.dim),
        ));
    }

    if area.width >= 44 {
        let hint = if matches!(
            app.screen,
            Screen::Wave | Screen::Library | Screen::Search | Screen::TrackList
        ) {
            "   t — текст · ? — подсказки"
        } else {
            "   ? — подсказки"
        };
        spans.push(Span::styled(hint, Style::new().fg(palette.dim)));
    }

    f.render_widget(Paragraph::new(Line::from(spans)), area);
}

fn screen_name(screen: Screen) -> &'static str {
    match screen {
        Screen::Login => "Вход",
        Screen::Wave => "Волна",
        Screen::Library => "Библиотека",
        Screen::Search => "Поиск",
        Screen::TrackList => "Треки",
        Screen::Settings => "Настройки",
        Screen::WaveSetup => "Настройки волны",
    }
}

fn draw_status(f: &mut Frame, app: &App, area: ratatui::prelude::Rect) {
    let palette = app.palette();
    let status = if app.status_message.is_empty() {
        "готово".to_string()
    } else {
        app.status_message.clone()
    };
    let flakes = app.config.decor.festive() && status.width() as u16 + 10 <= area.width;
    f.render_widget(
        Paragraph::new(Span::styled(
            format!(" {status}"),
            Style::new().fg(palette.dim),
        )),
        area,
    );
    if !flakes {
        return;
    }
    let flake = |i: u32| {
        let lit = (app.decor_phase + i).is_multiple_of(3);
        let color = if lit { palette.accent } else { palette.border };
        Span::styled(
            if lit { "❄" } else { "·" },
            Style::new().fg(color).bg(palette.bg),
        )
    };
    let line = Line::from(vec![
        flake(0),
        Span::raw(" "),
        flake(1),
        Span::raw(" "),
        flake(2),
        Span::raw(" "),
    ]);
    f.render_widget(Paragraph::new(line).alignment(Alignment::Right), area);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn civil_days_round_trip() {
        for day in [0, -1, 10_957, 11_017, 20_700, 30_000] {
            let (year, month, date) = civil_from_days(day);
            assert_eq!(days_from_civil(year, month, date), day);
        }
    }

    #[test]
    fn known_epoch_days_match() {
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        assert_eq!(days_from_civil(2000, 1, 1), 10_957);
        assert_eq!(days_from_civil(2000, 3, 1), 11_017);
        assert_eq!(days_from_civil(2026, 12, 8), 20_795);
    }

    #[test]
    fn new_year_countdown_stays_in_one_year() {
        let days = days_until_new_year();
        assert!((0..=366).contains(&days), "days = {days}");
    }

    #[test]
    fn pluralizes_days() {
        assert_eq!(plural_days(1), "день");
        assert_eq!(plural_days(2), "дня");
        assert_eq!(plural_days(4), "дня");
        assert_eq!(plural_days(5), "дней");
        assert_eq!(plural_days(11), "дней");
        assert_eq!(plural_days(14), "дней");
        assert_eq!(plural_days(21), "день");
        assert_eq!(plural_days(23), "дня");
        assert_eq!(plural_days(112), "дней");
    }
}

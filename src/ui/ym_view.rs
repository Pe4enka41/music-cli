use crate::app::App;
use crate::app::ym::YmAuthDialog;
use crate::core::types::format_time_ms;
use crate::core::ym::model::YmSection;
use crate::ui::hitboxes::HitAction;
use crate::ui::icons::{cells, fit_cells};
use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, List, ListItem, ListState, Paragraph, Wrap};

pub fn draw_ym_list(frame: &mut Frame, app: &mut App, mut area: Rect) {
    if area.height == 0 || area.width == 0 {
        return;
    }
    // Section bar: F1 Моя волна | F2 Лайки | F3 Плейлисты | F4 Поиск
    let tabs_area = Rect::new(area.x, area.y, area.width, 1);
    area.y = area.y.saturating_add(1);
    area.height = area.height.saturating_sub(1);

    let mut x = tabs_area.x;
    for section in YmSection::ALL {
        let label = format!("F{} {}", section.index() + 1, section.label());
        let width = cells(&label);
        if x.saturating_add(width) > tabs_area.x.saturating_add(tabs_area.width) {
            break;
        }
        let rect = Rect::new(x, tabs_area.y, width, 1);
        let style = if app.ym.section == section {
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD | Modifier::UNDERLINED)
        } else {
            Style::default().fg(Color::Rgb(150, 161, 181))
        };
        frame.render_widget(Paragraph::new(label).style(style), rect);
        app.hitboxes.add(rect, HitAction::YmSection(section));
        x = x.saturating_add(width).saturating_add(2);
    }

    // Account status bar + playlist breadcrumb
    if area.height > 0 {
        let info_area = Rect::new(area.x, area.y, area.width, 1);
        area.y = area.y.saturating_add(1);
        area.height = area.height.saturating_sub(1);

        let line = if let Some((_, title, _)) = &app.ym.open_playlist {
            if app.ym.section == YmSection::Playlists {
                Line::from(vec![
                    Span::styled("← Esc ", Style::default().fg(Color::Cyan)),
                    Span::styled(
                        format!("Плейлист: {title}"),
                        Style::default()
                            .fg(Color::White)
                            .add_modifier(Modifier::BOLD),
                    ),
                ])
            } else {
                account_status_line(app)
            }
        } else {
            account_status_line(app)
        };
        frame.render_widget(Paragraph::new(line), info_area);

        let account = app
            .ym
            .account
            .as_ref()
            .map(|account| (account.display_name.clone(), account.has_plus));
        if app.ym.section == YmSection::Playlists && app.ym.open_playlist.is_some() {
            let width = cells("← Esc ").min(info_area.width);
            app.hitboxes.add(
                Rect::new(info_area.x, info_area.y, width, 1),
                HitAction::YmBack,
            );
        } else if let Some((name, has_plus)) = account {
            let plus = if has_plus {
                " · Плюс"
            } else {
                " · без Плюса"
            };
            let label = format!("Аккаунт: {name}{plus}");
            let width = cells(&label).min(info_area.width);
            app.hitboxes.add(
                Rect::new(info_area.x, info_area.y, width, 1),
                HitAction::YmAccount,
            );
            let hint = "  · L: аккаунт · B: лайк · F5: обновить";
            let refresh_width = cells("F5: обновить");
            let start = info_area
                .x
                .saturating_add(cells(&format!("{label}{hint}")).saturating_sub(refresh_width));
            if start < info_area.right() {
                app.hitboxes.add(
                    Rect::new(start, info_area.y, refresh_width, 1).intersection(info_area),
                    HitAction::YmRefresh,
                );
            }
        } else {
            let text = "Не выполнен вход · L: войти (код или токен) · / поиск работает и без входа";
            let width = cells(text).min(info_area.width);
            app.hitboxes.add(
                Rect::new(info_area.x, info_area.y, width, 1),
                HitAction::YmAccount,
            );
        }
    }

    if area.height == 0 {
        return;
    }

    if app.ym.is_busy() {
        frame.render_widget(
            Paragraph::new("Загрузка из Яндекс Музыки…")
                .style(Style::default().fg(Color::Rgb(150, 161, 181))),
            area,
        );
        return;
    }

    if let Some(error) = &app.ym.error {
        frame.render_widget(
            Paragraph::new(error.as_str())
                .style(Style::default().fg(Color::LightRed))
                .wrap(Wrap { trim: true }),
            area,
        );
        return;
    }

    app.hitboxes.add(area, HitAction::TrackList);

    if app.ym.section == YmSection::Playlists && app.ym.open_playlist.is_none() {
        if app.ym.playlists.is_empty() {
            let msg = if app.ym.account.is_none() {
                "Нажми L, чтобы войти в Яндекс Музыку и увидеть плейлисты."
            } else {
                "Плейлистов пока нет. Нажми F5, чтобы обновить."
            };
            frame.render_widget(
                Paragraph::new(msg)
                    .style(Style::default().fg(Color::Rgb(120, 130, 148)))
                    .wrap(Wrap { trim: true }),
                area,
            );
            return;
        }
        let items: Vec<ListItem> = app
            .ym
            .playlists
            .iter()
            .enumerate()
            .map(|(idx, pl)| {
                let is_sel = idx == app.ym.selected;
                let count = format!("{} тр.", pl.track_count);
                let title_w = area
                    .width
                    .saturating_sub(cells(&count).saturating_add(5))
                    .max(8);
                let title = fit_cells(&pl.title, title_w);
                let style = if is_sel {
                    Style::default()
                        .fg(Color::Yellow)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(Color::White)
                };
                ListItem::new(Line::from(vec![
                    Span::styled(if is_sel { "▸ " } else { "  " }, style),
                    Span::styled(title, style),
                    Span::styled(
                        format!("  {count}"),
                        Style::default().fg(Color::Rgb(130, 142, 162)),
                    ),
                ]))
            })
            .collect();
        let mut state = ListState::default()
            .with_selected(Some(app.ym.selected))
            .with_offset(app.ym.scroll);
        frame.render_stateful_widget(List::new(items), area, &mut state);
        app.ym.scroll = state.offset();
        let count = app.ym.playlists.len();
        for row in 0..usize::from(area.height) {
            let idx = app.ym.scroll + row;
            if idx >= count {
                break;
            }
            app.hitboxes.add(
                Rect::new(area.x, area.y + row as u16, area.width, 1),
                HitAction::YmRow(idx),
            );
        }
        return;
    }

    let Some(tracks) = app.ym.current_tracks() else {
        return;
    };
    let count = tracks.len();
    if tracks.is_empty() {
        let msg = match app.ym.section {
            YmSection::Search => "Введи запрос через / и нажми Enter для поиска в Яндекс Музыке.",
            YmSection::Wave if app.ym.account.is_none() => {
                "Нажми L, чтобы войти в Яндекс Музыку и запустить «Мою волну»."
            }
            YmSection::Likes if app.ym.account.is_none() => {
                "Нажми L, чтобы войти в Яндекс Музыку и открыть лайки."
            }
            _ => "Список пуст. Нажми F5, чтобы обновить.",
        };
        frame.render_widget(
            Paragraph::new(msg)
                .style(Style::default().fg(Color::Rgb(120, 130, 148)))
                .wrap(Wrap { trim: true }),
            area,
        );
        return;
    }

    let playing_id = app.queue.current().map(|entry| entry.track_id);
    let items: Vec<ListItem> = tracks
        .iter()
        .enumerate()
        .map(|(idx, track)| {
            let is_sel = idx == app.ym.selected;
            let is_playing = playing_id == Some(track.track_id());
            let liked = app.ym.liked_ids.contains(&track.api_id());
            let dur = track
                .duration_ms
                .map(format_time_ms)
                .unwrap_or_else(|| "--:--".into());
            let heart = if liked { " ♥" } else { "" };
            let prefix = if is_playing {
                "▶ "
            } else if is_sel {
                "▸ "
            } else {
                "  "
            };
            let label = format!("{} — {}", track.artist, track.title);
            let avail_w = area
                .width
                .saturating_sub(cells(&dur).saturating_add(cells(heart)).saturating_add(4))
                .max(8);
            let text = fit_cells(&label, avail_w).to_owned();
            let style = if is_playing {
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD)
            } else if is_sel {
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD)
            } else if !track.available {
                Style::default().fg(Color::Rgb(90, 96, 110))
            } else {
                Style::default().fg(Color::White)
            };
            ListItem::new(Line::from(vec![
                Span::styled(prefix, style),
                Span::styled(text, style),
                Span::styled(
                    format!(" {dur}{heart}"),
                    Style::default().fg(Color::Rgb(120, 130, 148)),
                ),
            ]))
        })
        .collect();

    let mut state = ListState::default()
        .with_selected(Some(app.ym.selected))
        .with_offset(app.ym.scroll);
    frame.render_stateful_widget(List::new(items), area, &mut state);
    app.ym.scroll = state.offset();
    for row in 0..usize::from(area.height) {
        let idx = app.ym.scroll + row;
        if idx >= count {
            break;
        }
        app.hitboxes.add(
            Rect::new(area.x, area.y + row as u16, area.width, 1),
            HitAction::YmRow(idx),
        );
    }
}

fn account_status_line(app: &App) -> Line<'static> {
    if let Some(account) = &app.ym.account {
        let plus = if account.has_plus {
            " · Плюс"
        } else {
            " · без Плюса"
        };
        Line::from(vec![
            Span::styled("Аккаунт: ", Style::default().fg(Color::Rgb(120, 130, 148))),
            Span::styled(
                format!("{}{plus}", account.display_name),
                Style::default().fg(Color::Green),
            ),
            Span::styled(
                "  · L: аккаунт · B: лайк · F5: обновить",
                Style::default().fg(Color::Rgb(120, 130, 148)),
            ),
        ])
    } else {
        Line::from(vec![
            Span::styled(
                "Не выполнен вход ",
                Style::default().fg(Color::Rgb(180, 140, 90)),
            ),
            Span::styled(
                "· L: войти (код или токен) · / поиск работает и без входа",
                Style::default().fg(Color::Rgb(120, 130, 148)),
            ),
        ])
    }
}

pub fn draw_ym_auth_dialog(frame: &mut Frame, app: &App, area: Rect) {
    let Some(dialog) = &app.ym.auth_dialog else {
        return;
    };
    let width = area.width.saturating_sub(6).clamp(38, 66);
    let height = 13u16.min(area.height.saturating_sub(2));
    let x = area.x + (area.width.saturating_sub(width)) / 2;
    let y = area.y + (area.height.saturating_sub(height)) / 2;
    let popup = Rect::new(x, y, width, height);

    frame.render_widget(Clear, popup);
    let block = Block::default()
        .title(" Яндекс Музыка — аккаунт ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Yellow));
    let inner = block.inner(popup);
    frame.render_widget(block, popup);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(3), Constraint::Length(2)])
        .split(inner);

    match dialog {
        YmAuthDialog::DeviceCode { code, status, .. } => {
            let mut lines = Vec::new();
            if let Some(code) = code {
                lines.push(Line::from(vec![
                    Span::styled(
                        "1. Открой: ",
                        Style::default().fg(Color::Rgb(150, 161, 181)),
                    ),
                    Span::styled(
                        code.verification_url.clone(),
                        Style::default()
                            .fg(Color::Cyan)
                            .add_modifier(Modifier::UNDERLINED),
                    ),
                ]));
                lines.push(Line::from(vec![
                    Span::styled(
                        "2. Введи код: ",
                        Style::default().fg(Color::Rgb(150, 161, 181)),
                    ),
                    Span::styled(
                        code.user_code.clone(),
                        Style::default()
                            .fg(Color::Yellow)
                            .add_modifier(Modifier::BOLD),
                    ),
                ]));
                lines.push(Line::from(""));
            }
            lines.push(Line::from(Span::styled(
                status.clone(),
                Style::default().fg(Color::White),
            )));
            frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }), chunks[0]);
            frame.render_widget(
                Paragraph::new("Enter: открыть браузер · Tab: вставить токен · Esc: отмена")
                    .style(Style::default().fg(Color::Rgb(130, 142, 162)))
                    .wrap(Wrap { trim: true }),
                chunks[1],
            );
        }
        YmAuthDialog::TokenInput { input, status } => {
            let masked = "*".repeat(input.as_str().chars().count().min(40));
            let lines = vec![
                Line::from(Span::styled(
                    "OAuth-токен (скрыт при вводе):",
                    Style::default().fg(Color::Rgb(150, 161, 181)),
                )),
                Line::from(vec![
                    Span::styled("> ", Style::default().fg(Color::Yellow)),
                    Span::styled(masked, Style::default().fg(Color::White)),
                    Span::styled("▌", Style::default().fg(Color::Cyan)),
                ]),
                Line::from(""),
                Line::from(Span::styled(
                    status.clone(),
                    Style::default().fg(Color::White),
                )),
            ];
            frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }), chunks[0]);
            frame.render_widget(
                Paragraph::new("Enter: войти · Tab: вход по коду · Esc: отмена")
                    .style(Style::default().fg(Color::Rgb(130, 142, 162)))
                    .wrap(Wrap { trim: true }),
                chunks[1],
            );
        }
        YmAuthDialog::AccountMenu => {
            let lines = if let Some(acc) = &app.ym.account {
                vec![
                    Line::from(vec![
                        Span::styled(
                            "Пользователь: ",
                            Style::default().fg(Color::Rgb(150, 161, 181)),
                        ),
                        Span::styled(
                            acc.display_name.clone(),
                            Style::default()
                                .fg(Color::Green)
                                .add_modifier(Modifier::BOLD),
                        ),
                    ]),
                    Line::from(vec![
                        Span::styled(
                            "Яндекс Плюс: ",
                            Style::default().fg(Color::Rgb(150, 161, 181)),
                        ),
                        Span::styled(
                            if acc.has_plus {
                                "активен"
                            } else {
                                "нет (превью 30 сек)"
                            },
                            Style::default().fg(if acc.has_plus {
                                Color::Green
                            } else {
                                Color::Yellow
                            }),
                        ),
                    ]),
                    Line::from(""),
                    Line::from(Span::styled(
                        "Нажми Enter, чтобы выйти из аккаунта и удалить токен.",
                        Style::default().fg(Color::White),
                    )),
                ]
            } else {
                vec![Line::from("Вы не вошли в аккаунт.")]
            };
            frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }), chunks[0]);
            frame.render_widget(
                Paragraph::new("Enter: выйти из аккаунта · Esc: закрыть")
                    .style(Style::default().fg(Color::Rgb(130, 142, 162))),
                chunks[1],
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::App;
    use crate::config::AppConfig;
    use crate::core::types::SourceTab;
    use crate::core::ym::model::{YmAccountInfo, YmPlaylist, YmTrackItem};
    use crate::ui::hitboxes::HitAction;
    use crossterm::event::{Event, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    fn draw(app: &mut App, terminal: &mut Terminal<TestBackend>) {
        terminal.draw(|frame| crate::ui::draw(frame, app)).unwrap();
    }

    fn click(app: &mut App, action: &HitAction) {
        let rect = app.hitboxes.target(action).unwrap().rect;
        crate::ui::input::handle_event(
            app,
            Event::Mouse(MouseEvent {
                kind: MouseEventKind::Down(MouseButton::Left),
                column: rect.x,
                row: rect.y,
                modifiers: KeyModifiers::NONE,
            }),
        );
    }

    fn track(id: u64) -> YmTrackItem {
        YmTrackItem {
            id,
            album_id: None,
            title: format!("Track {id}"),
            artist: "Artist".into(),
            album: "Album".into(),
            duration_ms: Some(180_000),
            cover_url: None,
            available: true,
        }
    }

    #[test]
    fn yandex_search_tab_focuses_the_field_and_rows_start_tracks() {
        let (mut app, _commands, _events) = App::for_test(AppConfig::default());
        app.active_tab = SourceTab::Yandex;
        app.ym.search_tracks = vec![track(11), track(12)];
        let mut terminal = Terminal::new(TestBackend::new(120, 30)).unwrap();
        draw(&mut app, &mut terminal);

        click(&mut app, &HitAction::YmSection(YmSection::Search));
        assert_eq!(app.ym.section, YmSection::Search);
        assert!(app.search_focused);

        draw(&mut app, &mut terminal);
        click(&mut app, &HitAction::YmRow(1));
        assert_eq!(app.ym.selected, 1);
        assert!(app.queue.current().is_some());
    }

    #[test]
    fn yandex_playlist_opens_on_click() {
        let (mut app, _commands, _events) = App::for_test(AppConfig::default());
        app.active_tab = SourceTab::Yandex;
        app.ym.section = YmSection::Playlists;
        app.ym.playlists = vec![YmPlaylist {
            kind: 3,
            title: "Любимое".into(),
            track_count: 4,
        }];
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        draw(&mut app, &mut terminal);

        click(&mut app, &HitAction::YmRow(0));
        assert!(app.ym.open_playlist.is_some());
    }

    #[test]
    fn yandex_heart_toggles_the_playing_track() {
        let (mut app, _commands, _events) = App::for_test(AppConfig::default());
        app.active_tab = SourceTab::Yandex;
        app.ym.section = YmSection::Search;
        app.ym.account = Some(YmAccountInfo {
            uid: 1,
            login: "listener".into(),
            display_name: "Listener".into(),
            has_plus: true,
        });
        app.ym.search_tracks = vec![track(21)];
        let mut terminal = Terminal::new(TestBackend::new(120, 30)).unwrap();
        draw(&mut app, &mut terminal);
        click(&mut app, &HitAction::YmRow(0));
        draw(&mut app, &mut terminal);
        click(&mut app, &HitAction::YmLikeCurrent);
        assert!(app.ym.like_req.is_some());
    }
}


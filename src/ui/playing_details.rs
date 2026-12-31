use egui::{CornerRadius, Frame, Margin, Vec2};

use crate::app::App;
use crate::model::{Action, Page};
use crate::theme::{self, Icon};

use super::widgets;

/// Playback details occupy spare space only, leaving navigation and open panels intact.
pub(super) const PANEL_WIDTH: f32 = 278.0;

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    if app.show_queue_panel
        || app.show_lyrics_panel
        || app.show_friends_panel
        || ui.available_width() < (PANEL_WIDTH + super::topbar::least_width(ui.ctx())).max(850.0)
    {
        return;
    }
    let palette = app.palette;
    egui::Panel::right("playing-details")
        .exact_size(PANEL_WIDTH)
        .resizable(false)
        .show_separator_line(false)
        .frame(
            Frame::new()
                .fill(palette.panel)
                .corner_radius(CornerRadius::same(8))
                .outer_margin(Margin {
                    left: 4,
                    right: 8,
                    top: 8,
                    bottom: 8,
                })
                .inner_margin(Margin::same(12)),
        )
        .show(ui, |ui| {
            ui.shrink_clip_rect(ui.max_rect());
            egui::ScrollArea::vertical().show(ui, |ui| {
                let Some(now) = app.now_playing() else {
                    theme::text(
                        ui,
                        crate::i18n::gettext(app.locale, "Now playing"),
                        theme::bold(16.0),
                        palette.text,
                    );
                    return;
                };
                let context = app.playing_context_uri().and_then(|uri| {
                    let id = crate::util::uri_id(&uri)?;
                    if uri.starts_with("spotify:playlist:") {
                        app.known_playlist(id).map(|p| p.name.clone())
                    } else if uri.starts_with("spotify:album:") {
                        app.known_album(id).map(|a| a.name.clone())
                    } else if uri.starts_with("spotify:artist:") {
                        app.known_artist(id).map(|a| a.name.clone())
                    } else {
                        None
                    }
                });
                let heading = context
                    .map(|name| {
                        crate::i18n::gettext(app.locale, "Based on {name}").replace("{name}", &name)
                    })
                    .unwrap_or_else(|| {
                        crate::i18n::gettext(app.locale, "Now playing").into_owned()
                    });
                theme::text(ui, heading, theme::bold(14.0), palette.text);
                ui.add_space(12.0);
                let side = ui.available_width();
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(side), egui::Sense::hover());
                widgets::playing_cover(
                    ui,
                    &palette,
                    app.backend.art(),
                    "playing-details",
                    now.art_url.as_deref().or(now.art_small.as_deref()),
                    rect,
                    8.0,
                );
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    theme::text(ui, &now.title, theme::bold(16.0), palette.text);
                    if !now.is_episode {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let saved = app.is_saved(&now.uri).unwrap_or(false);
                            if theme::icon_button(
                                ui,
                                if saved {
                                    Icon::CircleCheck
                                } else {
                                    Icon::CirclePlus
                                },
                                18.0,
                                if saved {
                                    palette.accent
                                } else {
                                    palette.secondary
                                },
                                palette.text,
                                &crate::i18n::gettext(app.locale, "Save to Liked Songs"),
                            )
                            .clicked()
                            {
                                app.actions.push(Action::ToggleSaved(now.uri.clone()));
                            }
                        });
                    }
                });
                for artist in &now.artists {
                    if let Some(id) = &artist.id {
                        if theme::link(ui, &artist.name, theme::medium(13.0), palette.secondary)
                            .clicked()
                        {
                            app.actions.push(Action::Open(Page::Artist(id.clone())));
                        }
                    } else {
                        theme::text(ui, &artist.name, theme::regular(13.0), palette.secondary);
                    }
                }
                if let Some(reference) = now.artists.first()
                    && let Some(id) = reference.id.as_deref()
                {
                    let uri = format!("spotify:artist:{id}");
                    if !app.play_count_reads.contains_key(&uri) {
                        app.actions.push(Action::RequestPlayCounts(uri.clone()));
                    }
                    let image = app
                        .known_artist(id)
                        .and_then(|a| crate::api::models::pick_image(&a.images, app.art_px(side)))
                        .map(str::to_owned);
                    let following = app.is_saved(&uri).unwrap_or(false);
                    let profile = app.artist_profiles.get(&uri);
                    ui.add_space(16.0);
                    Frame::new()
                        .fill(palette.surface)
                        .corner_radius(8)
                        .show(ui, |ui| {
                            ui.set_width(side);
                            let (image_rect, _) = ui.allocate_exact_size(
                                egui::vec2(side, side * 0.67),
                                egui::Sense::hover(),
                            );
                            widgets::paint_cover(
                                ui,
                                &palette,
                                image.as_deref(),
                                image_rect,
                                8.0,
                                Icon::Music,
                                Some(app.backend.art()),
                            );
                            let shade =
                                egui::Rect::from_min_size(image_rect.min, egui::vec2(side, 32.0));
                            widgets::paint_vertical_gradient(
                                ui,
                                shade,
                                egui::Color32::from_black_alpha(180),
                                egui::Color32::TRANSPARENT,
                            );
                            ui.painter().text(
                                image_rect.left_top() + egui::vec2(10.0, 8.0),
                                egui::Align2::LEFT_TOP,
                                crate::i18n::gettext(app.locale, "About the artist"),
                                theme::bold(14.0),
                                egui::Color32::WHITE,
                            );
                            Frame::new().inner_margin(Margin::same(12)).show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.set_width((side - 24.0).max(0.0));
                                    ui.add_space(2.0);
                                    ui.horizontal(|ui| {
                                        theme::text(
                                            ui,
                                            &reference.name,
                                            theme::bold(15.0),
                                            palette.text,
                                        );
                                        if profile.and_then(|p| p.verified) == Some(true) {
                                            theme::icon(ui, Icon::BadgeCheck, 14.0, palette.accent);
                                        }
                                    });
                                    ui.horizontal(|ui| {
                                        if let Some(count) = app.play_counts.get(&uri) {
                                            let label = crate::i18n::ngettext(
                                                app.locale,
                                                "{count} monthly listener",
                                                "{count} monthly listeners",
                                                u32::try_from(*count).unwrap_or(u32::MAX),
                                            )
                                            .replace("{count}", &crate::util::format_count(*count));
                                            theme::text(
                                                ui,
                                                label,
                                                theme::regular(12.0),
                                                palette.secondary,
                                            );
                                        }
                                        if theme::pill_button(
                                            ui,
                                            &palette,
                                            &crate::i18n::pgettext(
                                                app.locale,
                                                "artist",
                                                if following { "Following" } else { "Follow" },
                                            ),
                                            false,
                                        )
                                        .clicked()
                                        {
                                            app.actions.push(Action::ToggleSaved(uri.clone()));
                                        }
                                    });
                                    if let Some(bio) = profile.and_then(|p| p.biography.as_deref())
                                    {
                                        let mut preview: String = bio.chars().take(220).collect();
                                        if preview.len() < bio.len() {
                                            preview.push('…');
                                        }
                                        theme::text(
                                            ui,
                                            preview,
                                            theme::regular(12.0),
                                            palette.secondary,
                                        );
                                    }
                                });
                            });
                        });
                }
                if !now.is_episode && !now.artists.is_empty() {
                    ui.add_space(16.0);
                    Frame::new()
                        .fill(palette.surface)
                        .corner_radius(8)
                        .inner_margin(Margin::same(12))
                        .show(ui, |ui| {
                            ui.set_width((side - 24.0).max(0.0));
                            theme::text(
                                ui,
                                crate::i18n::gettext(app.locale, "Credits"),
                                theme::bold(15.0),
                                palette.text,
                            );
                            ui.add_space(4.0);
                            theme::text(
                                ui,
                                crate::i18n::gettext(app.locale, "Artists"),
                                theme::medium(13.0),
                                palette.secondary,
                            );
                            for artist in &now.artists {
                                if let Some(id) = &artist.id {
                                    if theme::link(
                                        ui,
                                        &artist.name,
                                        theme::medium(13.0),
                                        palette.text,
                                    )
                                    .clicked()
                                    {
                                        app.actions.push(Action::Open(Page::Artist(id.clone())));
                                    }
                                } else {
                                    theme::text(
                                        ui,
                                        &artist.name,
                                        theme::regular(13.0),
                                        palette.text,
                                    );
                                }
                            }
                        });
                }
            });
        });
}

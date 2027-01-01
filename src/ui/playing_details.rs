use egui::{Frame, Margin, Vec2, pos2};

use crate::app::App;
use crate::model::{Action, Page};
use crate::theme::{self, Icon};

use super::widgets;

/// Playback details occupy spare space only, leaving navigation and open panels intact.
pub(super) const PANEL_WIDTH: f32 = 275.0;

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    if app.show_queue_panel
        || app.show_lyrics_panel
        || app.show_friends_panel
        || ui.available_width() < 850.0
    {
        return;
    }
    let palette = app.palette;
    egui::Panel::right("playing-details")
        .exact_size(PANEL_WIDTH)
        .resizable(false)
        .show_separator_line(false)
        .frame(theme::panel_frame(&palette, false).inner_margin(Margin {
            left: 12,
            right: 12,
            top: 15,
            bottom: 0,
        }))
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
                theme::text(ui, heading, theme::bold(12.5), palette.text);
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
                    6.0,
                );
                ui.add_space(7.0);
                let words = ui.cursor().top();
                ui.spacing_mut().item_spacing.y = 1.0;
                ui.spacing_mut().interact_size.y = 14.0;
                let button = if now.is_episode { 0.0 } else { 28.0 };
                ui.scope(|ui| {
                    ui.set_max_width((side - button).max(0.0));
                    let title = crate::bidi::layout(
                        ui.painter(),
                        &now.title,
                        theme::bold(16.5),
                        palette.text,
                        ui.available_width().max(1.0),
                        1,
                        Some('…'),
                    );
                    ui.add(egui::Label::new(title).selectable(false));
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = egui::vec2(0.0, 1.0);
                        for (index, artist) in now.artists.iter().enumerate() {
                            if index > 0 {
                                theme::text(ui, ", ", theme::regular(11.0), palette.secondary);
                            }
                            if let Some(id) = &artist.id {
                                if theme::link(
                                    ui,
                                    &artist.name,
                                    theme::regular(11.0),
                                    palette.secondary,
                                )
                                .clicked()
                                {
                                    app.actions.push(Action::Open(Page::Artist(id.clone())));
                                }
                            } else {
                                theme::text(
                                    ui,
                                    &artist.name,
                                    theme::regular(11.0),
                                    palette.secondary,
                                );
                            }
                        }
                    });
                });
                if !now.is_episode {
                    let saved = app.is_saved(&now.uri).unwrap_or(false);
                    let id = ui.make_persistent_id("playing-details-save");
                    let cell = egui::Rect::from_center_size(
                        pos2(rect.right() - 6.0, (words + ui.cursor().top()) / 2.0),
                        Vec2::splat(26.0),
                    );
                    if theme::icon_button_in_cell(
                        ui,
                        id,
                        cell,
                        if saved {
                            Icon::CircleCheckFilled
                        } else {
                            Icon::CirclePlus
                        },
                        13.0,
                        if saved {
                            palette.accent
                        } else {
                            palette.secondary
                        },
                        palette.text,
                        false,
                        &crate::i18n::gettext(app.locale, "Save to Liked Songs"),
                    )
                    .clicked()
                    {
                        app.actions.push(Action::ToggleSaved(now.uri.clone()));
                    }
                }
                if let Some(reference) = now.artists.first()
                    && let Some(id) = reference.id.as_deref()
                {
                    let uri = format!("spotify:artist:{id}");
                    if !app.play_count_reads.contains_key(&uri) {
                        app.actions.push(Action::RequestPlayCounts(uri.clone()));
                    }
                    // The overview read for the listener count carries a picture;
                    // the Web API's artist is the fallback.
                    let image = app
                        .artist_profiles
                        .get(&uri)
                        .and_then(|profile| profile.image.clone())
                        .or_else(|| {
                            app.known_artist(id)
                                .and_then(|a| {
                                    crate::api::models::pick_image(&a.images, app.art_px(side))
                                })
                                .map(str::to_owned)
                        });
                    if image.is_none()
                        && app.network_reachable
                        && app.is_connected()
                        && app.artist_pages.get(id).is_none_or(|page| {
                            matches!(page.artist, crate::model::Loadable::NotLoaded)
                        })
                    {
                        app.actions
                            .push(Action::RequestArtistDetails(id.to_string()));
                    }
                    let following = app.is_saved(&uri).unwrap_or(false);
                    let profile = app.artist_profiles.get(&uri);
                    let verified = profile.and_then(|p| p.verified) == Some(true);
                    let biography = profile.and_then(|p| p.biography.clone());
                    ui.add_space(20.0);
                    Frame::new()
                        .fill(palette.surface)
                        .corner_radius(6)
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
                                6.0,
                                Icon::Music,
                                Some(app.backend.art()),
                            );
                            let shade =
                                egui::Rect::from_min_size(image_rect.min, egui::vec2(side, 48.0));
                            widgets::paint_vertical_gradient(
                                ui,
                                shade,
                                egui::Color32::from_black_alpha(140),
                                egui::Color32::TRANSPARENT,
                            );
                            ui.painter().text(
                                image_rect.left_top() + egui::vec2(12.0, 12.0),
                                egui::Align2::LEFT_TOP,
                                crate::i18n::gettext(app.locale, "About the artist"),
                                theme::bold(12.5),
                                egui::Color32::WHITE,
                            );
                            Frame::new().inner_margin(Margin::same(12)).show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.set_width((side - 24.0).max(0.0));
                                    ui.horizontal(|ui| {
                                        theme::text(
                                            ui,
                                            &reference.name,
                                            theme::bold(12.5),
                                            palette.text,
                                        );
                                        if verified {
                                            theme::icon(
                                                ui,
                                                Icon::BadgeCheckFilled,
                                                12.0,
                                                egui::Color32::from_rgb(190, 240, 200),
                                            );
                                        }
                                    });
                                    ui.add_space(6.0);
                                    // The button takes its room first, so a long
                                    // listener count wraps instead of sliding under it.
                                    ui.allocate_ui_with_layout(
                                        egui::vec2(side - 24.0, 24.0),
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if follow_button(ui, app, following).clicked() {
                                                app.actions.push(Action::ToggleSaved(uri.clone()));
                                            }
                                            ui.with_layout(
                                                egui::Layout::left_to_right(egui::Align::Center),
                                                |ui| {
                                                    if let Some(count) = app.play_counts.get(&uri) {
                                                        let label = crate::i18n::ngettext(
                                                            app.locale,
                                                            "{count} monthly listener",
                                                            "{count} monthly listeners",
                                                            u32::try_from(*count)
                                                                .unwrap_or(u32::MAX),
                                                        )
                                                        .replace(
                                                            "{count}",
                                                            &crate::util::format_count(*count),
                                                        );
                                                        ui.add(
                                                            egui::Label::new(
                                                                egui::RichText::new(label)
                                                                    .font(theme::regular(11.0))
                                                                    .color(palette.secondary),
                                                            )
                                                            .wrap(),
                                                        );
                                                    }
                                                },
                                            );
                                        },
                                    );
                                    ui.add_space(4.0);
                                    if let Some(bio) = biography.as_deref() {
                                        let mut preview: String = bio.chars().take(220).collect();
                                        if preview.len() < bio.len() {
                                            preview.push('…');
                                        }
                                        theme::text(
                                            ui,
                                            preview,
                                            theme::regular(11.0),
                                            palette.secondary,
                                        );
                                    }
                                });
                            });
                        });
                }
                if !now.is_episode && !now.artists.is_empty() {
                    ui.add_space(13.0);
                    Frame::new()
                        .fill(palette.surface)
                        .corner_radius(6)
                        .inner_margin(Margin::same(12))
                        .show(ui, |ui| {
                            ui.set_width((side - 24.0).max(0.0));
                            theme::text(
                                ui,
                                crate::i18n::gettext(app.locale, "Credits"),
                                theme::bold(12.5),
                                palette.text,
                            );
                            for artist in &now.artists {
                                ui.add_space(10.0);
                                ui.allocate_ui_with_layout(
                                    egui::vec2(side - 24.0, 30.0),
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if let Some(id) = &artist.id {
                                            let uri = format!("spotify:artist:{id}");
                                            let following = app.is_saved(&uri).unwrap_or(false);
                                            if follow_button(ui, app, following).clicked() {
                                                app.actions.push(Action::ToggleSaved(uri));
                                            }
                                        }
                                        ui.with_layout(
                                            egui::Layout::top_down(egui::Align::Min),
                                            |ui| {
                                                if let Some(id) = &artist.id {
                                                    if theme::link(
                                                        ui,
                                                        &artist.name,
                                                        theme::medium(11.5),
                                                        palette.text,
                                                    )
                                                    .clicked()
                                                    {
                                                        app.actions.push(Action::Open(
                                                            Page::Artist(id.clone()),
                                                        ));
                                                    }
                                                } else {
                                                    theme::text(
                                                        ui,
                                                        &artist.name,
                                                        theme::medium(11.5),
                                                        palette.text,
                                                    );
                                                }
                                                theme::text(
                                                    ui,
                                                    crate::i18n::gettext(app.locale, "Main Artist"),
                                                    theme::regular(11.0),
                                                    palette.secondary,
                                                );
                                            },
                                        );
                                    },
                                );
                            }
                        });
                }
                if matches!(app.queue, crate::model::Loadable::NotLoaded)
                    && app.network_reachable
                    && app.is_connected()
                {
                    app.actions.push(Action::RefreshQueue);
                }
                if let Some(next) = app.queue.get().and_then(|queue| queue.queue.first()) {
                    ui.add_space(13.0);
                    Frame::new()
                        .fill(palette.surface)
                        .corner_radius(6)
                        .inner_margin(Margin::same(12))
                        .show(ui, |ui| {
                            ui.set_width((side - 24.0).max(0.0));
                            theme::text(
                                ui,
                                crate::i18n::gettext(app.locale, "Next up"),
                                theme::bold(12.5),
                                palette.text,
                            );
                            ui.add_space(8.0);
                            ui.horizontal(|ui| {
                                let image_size = 48.0;
                                let (next_rect, _) = ui.allocate_exact_size(
                                    Vec2::splat(image_size),
                                    egui::Sense::hover(),
                                );
                                widgets::paint_cover(
                                    ui,
                                    &palette,
                                    next.image(app.art_px(image_size)),
                                    next_rect,
                                    4.0,
                                    Icon::Music,
                                    Some(app.backend.art()),
                                );
                                ui.vertical(|ui| {
                                    theme::text(
                                        ui,
                                        next.name(),
                                        theme::semibold(12.0),
                                        palette.text,
                                    );
                                    theme::text(
                                        ui,
                                        next.subtitle(),
                                        theme::regular(11.0),
                                        palette.secondary,
                                    );
                                });
                            });
                        });
                }
            });
        });
}

/// The outlined Follow / Following pill of the artist card and credits.
fn follow_button(ui: &mut egui::Ui, app: &App, following: bool) -> egui::Response {
    let label = crate::i18n::pgettext(
        app.locale,
        "artist",
        if following { "Following" } else { "Follow" },
    );
    let palette = app.palette;
    ui.spacing_mut().button_padding = egui::vec2(12.0, 4.0);
    ui.add(
        egui::Button::new(
            egui::RichText::new(label.as_ref())
                .font(theme::bold(11.0))
                .color(palette.text),
        )
        .fill(egui::Color32::TRANSPARENT)
        .stroke(egui::Stroke::new(1.0, palette.dim))
        .corner_radius(12)
        .min_size(egui::vec2(0.0, 24.0)),
    )
}

use egui::{CornerRadius, Frame, Margin, Vec2};

use crate::app::App;
use crate::model::{Action, Page};
use crate::theme::{self, Icon};

use super::widgets;

/// Playback details occupy spare space only, leaving navigation and open panels intact.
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
        .exact_size(266.0)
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
                .inner_margin(Margin::same(14)),
        )
        .show(ui, |ui| {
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
                theme::text(
                    ui,
                    context
                        .as_deref()
                        .unwrap_or(&crate::i18n::gettext(app.locale, "Now playing")),
                    theme::bold(16.0),
                    palette.text,
                );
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
                theme::text(ui, &now.title, theme::bold(22.0), palette.text);
                for artist in &now.artists {
                    if let Some(id) = &artist.id {
                        if theme::link(ui, &artist.name, theme::medium(14.0), palette.secondary)
                            .clicked()
                        {
                            app.actions.push(Action::Open(Page::Artist(id.clone())));
                        }
                    } else {
                        theme::text(ui, &artist.name, theme::regular(14.0), palette.secondary);
                    }
                }
                if !now.is_episode {
                    let saved = app.is_saved(&now.uri).unwrap_or(false);
                    if theme::icon_button(
                        ui,
                        if saved {
                            Icon::CircleCheck
                        } else {
                            Icon::CirclePlus
                        },
                        20.0,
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
                }
                if let Some(artist) = now
                    .artists
                    .first()
                    .and_then(|a| a.id.as_deref())
                    .and_then(|id| app.known_artist(id))
                    .cloned()
                {
                    ui.add_space(16.0);
                    egui::Frame::new()
                        .fill(palette.surface)
                        .corner_radius(8)
                        .inner_margin(Margin::same(12))
                        .show(ui, |ui| {
                            theme::text(
                                ui,
                                crate::i18n::gettext(app.locale, "About the artist"),
                                theme::bold(16.0),
                                palette.text,
                            );
                            ui.add_space(8.0);
                            if let Some(image) =
                                crate::api::models::pick_image(&artist.images, app.art_px(side))
                            {
                                let (rect, _) = ui.allocate_exact_size(
                                    egui::vec2(ui.available_width(), 112.0),
                                    egui::Sense::hover(),
                                );
                                widgets::paint_cover(
                                    ui,
                                    &palette,
                                    Some(image),
                                    rect,
                                    8.0,
                                    Icon::Music,
                                    Some(app.backend.art()),
                                );
                            }
                            theme::text(ui, &artist.name, theme::semibold(16.0), palette.text);
                            if let Some(count) = app.play_counts.get(&artist.uri) {
                                let label = crate::i18n::ngettext(
                                    app.locale,
                                    "{count} monthly listener",
                                    "{count} monthly listeners",
                                    u32::try_from(*count).unwrap_or(u32::MAX),
                                )
                                .replace("{count}", &crate::util::format_count(*count));
                                theme::text(ui, label, theme::regular(13.0), palette.secondary);
                            }
                            let following = app.is_saved(&artist.uri).unwrap_or(false);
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
                                app.actions.push(Action::ToggleSaved(artist.uri.clone()));
                            }
                        });
                }
            });
        });
}

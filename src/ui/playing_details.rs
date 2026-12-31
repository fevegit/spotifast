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
        .exact_size(270.0)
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
            let Some(now) = app.now_playing() else {
                theme::text(
                    ui,
                    crate::i18n::gettext(app.locale, "Now playing"),
                    theme::bold(16.0),
                    palette.text,
                );
                return;
            };
            theme::text(
                ui,
                crate::i18n::gettext(app.locale, "Now playing"),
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
            if let Some(id) = now.artists.first().and_then(|artist| artist.id.as_deref())
                && let Some(artist) = app.known_artist(id)
                && let Some(image) =
                    crate::api::models::pick_image(&artist.images, app.art_px(side))
            {
                ui.add_space(18.0);
                theme::text(
                    ui,
                    crate::i18n::gettext(app.locale, "About the artist"),
                    theme::bold(16.0),
                    palette.text,
                );
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(side), egui::Sense::hover());
                widgets::paint_cover(
                    ui,
                    &palette,
                    Some(image),
                    rect,
                    8.0,
                    Icon::Music,
                    Some(app.backend.art()),
                );
                theme::text(ui, &artist.name, theme::semibold(15.0), palette.text);
            }
        });
}

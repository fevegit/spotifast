use crate::app::App;
use crate::i18n::gettext;
use crate::model::{Action, Page};
use crate::theme::{self, Icon};

use super::widgets;

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    let palette = theme::Palette::dark();
    let bounds = ui.max_rect();
    fastframe_titlebar::drag(ui, bounds);
    ui.painter()
        .rect_filled(bounds, 12.0, egui::Color32::from_rgb(24, 24, 24));
    let now = app.now_playing();
    ui.scope_builder(egui::UiBuilder::new().max_rect(bounds.shrink(10.0)), |ui| {
        ui.horizontal(|ui| {
            let (cover, _) = ui.allocate_exact_size(egui::vec2(76.0, 76.0), egui::Sense::hover());
            widgets::playing_cover(
                ui,
                &palette,
                app.backend.art(),
                "spotify-mini",
                now.as_ref()
                    .and_then(|n| n.art_url.as_deref().or(n.art_small.as_deref())),
                cover,
                6.0,
            );
            ui.vertical(|ui| {
                if let Some(now) = &now {
                    theme::text(ui, &now.title, theme::bold(16.0), palette.text);
                    if let Some(artist) = now.artists.first() {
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
                } else {
                    theme::text(
                        ui,
                        gettext(app.locale, "Nothing playing"),
                        theme::medium(14.0),
                        palette.secondary,
                    );
                }
            });
        });
        ui.horizontal_centered(|ui| {
            for (icon, label, action) in [
                (
                    Icon::SkipBackFilled,
                    gettext(app.locale, "Previous"),
                    Action::Previous,
                ),
                (
                    if app.believed_playing() {
                        Icon::PauseFilled
                    } else {
                        Icon::PlayFilled
                    },
                    gettext(app.locale, "Play / Pause"),
                    Action::TogglePlay,
                ),
                (
                    Icon::SkipForwardFilled,
                    gettext(app.locale, "Next"),
                    Action::Next,
                ),
                (
                    Icon::Expand,
                    gettext(app.locale, "Expand"),
                    Action::ToggleSpotifyMini,
                ),
            ] {
                if theme::icon_button(ui, icon, 18.0, palette.secondary, palette.text, &label)
                    .clicked()
                {
                    app.actions.push(action);
                }
            }
        });
    });
}

use egui::{Align, Align2, Layout, Rect, UiBuilder, pos2, vec2};

use crate::app::App;
use crate::i18n::gettext;
use crate::model::{Action, Page};
use crate::theme::{self, Icon};
use crate::util;

use super::widgets::{self, SliderEvent};

const MARGIN: f32 = 12.0;
const GAP: f32 = 14.0;

/// The compact player in the style of Spotify's own: the cover fills the
/// height, with the song, the transport and the progress beside it.
pub fn show(app: &mut App, ui: &mut egui::Ui) {
    let palette = theme::Palette::dark();
    let bounds = ui.max_rect();
    fastframe_titlebar::drag(ui, bounds);
    ui.painter()
        .rect_filled(bounds, 8.0, egui::Color32::from_rgb(18, 18, 18));
    let inner = bounds.shrink(MARGIN);
    let now = app.now_playing();

    let cover = Rect::from_min_size(inner.min, vec2(inner.height(), inner.height()));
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

    let side = Rect::from_min_max(pos2(cover.right() + GAP, inner.top()), inner.max);

    // The way back to the full window keeps the corner; the song gets the rest.
    let corner = Rect::from_min_size(pos2(side.right() - 22.0, side.top()), vec2(22.0, 22.0));
    ui.scope_builder(UiBuilder::new().max_rect(corner), |ui| {
        if theme::icon_button(
            ui,
            Icon::Expand,
            14.0,
            palette.secondary,
            palette.text,
            &gettext(app.locale, "Restore"),
        )
        .clicked()
        {
            app.actions.push(Action::ToggleSpotifyMini);
        }
    });

    let song = Rect::from_min_max(side.min, pos2(corner.left() - 6.0, side.top() + 40.0));
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(song)
            .layout(Layout::top_down(Align::Min)),
        |ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            let Some(now) = &now else {
                theme::text(
                    ui,
                    gettext(app.locale, "Nothing playing"),
                    theme::medium(13.0),
                    palette.secondary,
                );
                return;
            };
            theme::text(ui, &now.title, theme::bold(14.0), palette.text);
            let Some(artist) = now.artists.first() else {
                return;
            };
            let font = theme::regular(11.5);
            match &artist.id {
                Some(id) => {
                    if theme::link(ui, &artist.name, font, palette.secondary).clicked() {
                        app.actions.push(Action::Open(Page::Artist(id.clone())));
                    }
                }
                None => {
                    theme::text(ui, &artist.name, font, palette.secondary);
                }
            }
        },
    );

    let playing = app.believed_playing();
    let centre = pos2(side.center().x, side.top() + 62.0);
    let cell = |offset: f32, size: f32| {
        Rect::from_center_size(pos2(centre.x + offset, centre.y), vec2(size, size))
    };
    for (id, offset, icon, label, action) in [
        (
            "spotify-mini-previous",
            -40.0,
            Icon::SkipBackFilled,
            gettext(app.locale, "Previous"),
            Action::Previous,
        ),
        (
            "spotify-mini-next",
            40.0,
            Icon::SkipForwardFilled,
            gettext(app.locale, "Next"),
            Action::Next,
        ),
    ] {
        if theme::icon_button_in_cell(
            ui,
            egui::Id::unique(id),
            cell(offset, 28.0),
            icon,
            16.0,
            palette.secondary,
            palette.text,
            false,
            &label,
        )
        .clicked()
        {
            app.actions.push(action);
        }
    }
    let (icon, label) = if playing {
        (Icon::PauseFilled, gettext(app.locale, "Pause"))
    } else {
        (Icon::PlayFilled, gettext(app.locale, "Play"))
    };
    if theme::circle_button_in_cell(
        ui,
        egui::Id::unique("spotify-mini-play"),
        cell(0.0, 32.0),
        icon,
        32.0,
        palette.text,
        palette.text_hover(),
        palette.window,
        &label,
    )
    .clicked()
    {
        app.actions.push(Action::TogglePlay);
    }

    let (position, duration) = now
        .as_ref()
        .map_or((0, 0), |now| (now.position_ms, now.duration_ms));
    let fraction = if duration > 0 {
        position as f32 / duration as f32
    } else {
        0.0
    };
    let shown = app
        .seek_preview
        .map_or(position, |value| (value * duration as f32) as u32);
    let row = side.bottom() - 8.0;
    let time = theme::regular(10.5);
    for (x, align, value) in [
        (side.left(), Align2::LEFT_CENTER, shown),
        (side.right(), Align2::RIGHT_CENTER, duration),
    ] {
        ui.painter().text(
            pos2(x, row),
            align,
            util::format_duration_ms(value),
            time.clone(),
            palette.secondary,
        );
    }
    match widgets::thin_slider_at(
        ui,
        &palette,
        egui::Id::unique("spotify-mini-seek"),
        &gettext(app.locale, "Playback position (%)"),
        fraction,
        Rect::from_min_max(
            pos2(side.left() + 36.0, row - 8.0),
            pos2(side.right() - 36.0, row + 8.0),
        ),
        None,
    ) {
        SliderEvent::Dragging(value) => app.seek_preview = Some(value),
        SliderEvent::Committed(value) => {
            app.seek_preview = None;
            if duration > 0 {
                app.actions
                    .push(Action::Seek((value * duration as f32) as u32));
            }
        }
        SliderEvent::None => {}
    }
}

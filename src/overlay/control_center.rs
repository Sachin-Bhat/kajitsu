mod art;
mod cava;
mod devices;
mod fader;
mod media;
mod player;
mod visualizer;
pub mod wave;

use amane::{
    Audio, Button, Center, Column, Padding, Pointer, Rectangle, Row, Service, Text, Weight, Widget,
    children,
};

use super::{Overlay, PanelView, Region};
use crate::audio::Direction;
use crate::fonts;
use crate::liquid::{self, Blob};
use crate::theme::Theme;

const MAX_WIDTH: f32 = 780.0;
// 276 tall on screen, just enough for the media card's details, plus what hides past the top edge
const HEIGHT: f32 = 276.0 + EDGE_OVERLAP;
const RADIUS: f32 = 30.0;

/*
 * the panel reaches past the top edge by more than its corner radius, so
 * its sides meet the edge straight; with the round corners on screen the
 * melt narrows once it stops moving
 */
const EDGE_OVERLAP: f32 = 40.0;

// how far past its own height it slides to let go of the edge
const HIDDEN_MARGIN: f32 = 32.0;

const PADDING: Padding = Padding {
    top: EDGE_OVERLAP + 18.0,
    right: 18.0,
    bottom: 18.0,
    left: 18.0,
};

const INNER_HEIGHT: f32 = HEIGHT - PADDING.top - PADDING.bottom;

const GAP: f32 = 14.0;

const FADERS_WIDTH: f32 = 120.0;
const CARD_RADIUS: f32 = 20.0;
const DEVICE_BUTTON_HEIGHT: f32 = 30.0;

const VOLUME_ICON: &str = "󰕾";
const MICROPHONE_ICON: &str = "󰍬";

// none while fully hidden
pub fn view(overlay: &Overlay, theme: &Theme, screen: Region) -> Option<PanelView> {
    let progress = overlay.control_center.progress.value();

    if progress <= 0.001 {
        return None;
    }

    let width = MAX_WIDTH.min(screen.width - 64.0);

    let x = (screen.width - width) / 2.0;

    let hidden = -(HEIGHT + HIDDEN_MARGIN);

    let y = -EDGE_OVERLAP + hidden * (1.0 - progress);

    let blob = Blob::new(x, y, width, HEIGHT)
        .radius(RADIUS)
        .child(content(overlay, theme, width));

    let input = Region {
        x,
        y,
        width,
        height: HEIGHT,
    };

    // fully out it hangs from the top edge, and its melted corners spread a little past its sides
    let reach = Region {
        x: x - liquid::CONNECTION,
        y: 0.0,
        width: width + liquid::CONNECTION * 2.0,
        height: -EDGE_OVERLAP + HEIGHT + liquid::CONNECTION,
    };

    Some(PanelView { blob, input, reach })
}

fn content(overlay: &Overlay, theme: &Theme, width: f32) -> Rectangle {
    let card_width = (width - PADDING.left - PADDING.right - FADERS_WIDTH - GAP).max(0.0);
    let output_limit = Direction::Output.limit();
    let input_limit = Direction::Input.limit();
    let state = Audio::read();
    let sliders = faders(
        &state,
        theme,
        output_limit,
        input_limit,
        overlay.audio_devices,
    );
    let audio_devices = overlay.audio_devices.then(|| {
        devices::view(
            &state,
            theme,
            card_width,
            INNER_HEIGHT,
            output_limit,
            input_limit,
        )
    });
    drop(state);

    let card: Box<dyn Widget> = match audio_devices {
        Some(devices) => Box::new(devices),
        None => Box::new(media::view(overlay, theme, card_width, INNER_HEIGHT)),
    };
    let row = Row::new(vec![Box::new(sliders), card]).gap(GAP);

    Rectangle::new()
        .width(width)
        .height(HEIGHT)
        .padding(PADDING)
        .on_hover(Overlay::hover_control_center)
        .child(row)
}

fn faders(
    state: &Audio,
    theme: &Theme,
    output_limit: u8,
    input_limit: u8,
    devices_open: bool,
) -> Rectangle {
    let volume = fader::Fader {
        icon: VOLUME_ICON,
        level: state.volume(),
        limit: output_limit,
        muted: state.muted(),
        set: |volume| Direction::Output.set_volume(volume),
        toggle_mute: Audio::toggle_mute,
    };

    let microphone = fader::Fader {
        icon: MICROPHONE_ICON,
        level: state.microphone_volume(),
        limit: input_limit,
        muted: state.microphone_muted(),
        set: |volume| Direction::Input.set_volume(volume),
        toggle_mute: Audio::toggle_microphone_mute,
    };

    let height = INNER_HEIGHT - 18.0 - DEVICE_BUTTON_HEIGHT;
    let row = Row::new(children![
        fader::view(volume, theme, height),
        fader::view(microphone, theme, height)
    ])
    .gap(4.0);
    let device_button = Rectangle::new()
        .width(FADERS_WIDTH - 16.0)
        .height(DEVICE_BUTTON_HEIGHT)
        .radius(10.0)
        .fill(theme.selected_surface)
        .align_child(Center, Center)
        .cursor(Pointer)
        .on_click(|button| {
            if button == Button::Left {
                let mut overlay = Overlay::write();
                overlay.audio_devices = !overlay.audio_devices;
            }
        })
        .child(
            Text::new(if devices_open {
                "Back to media"
            } else {
                "Audio devices"
            })
            .size(12.0)
            .font(fonts::BODY)
            .weight(Weight::SemiBold)
            .color(theme.text),
        );
    let column = Column::new(children![row, device_button])
        .gap(6.0)
        .align(Center);

    Rectangle::new()
        .width(FADERS_WIDTH)
        .height(INNER_HEIGHT)
        .radius(CARD_RADIUS)
        .fill(theme.surface)
        .align_child(Center, Center)
        .child(column)
}

// "toggle", "show" or "hide"
pub fn ipc(arguments: &[String]) -> String {
    let command = arguments.first().map(String::as_str).unwrap_or("toggle");

    let shown = Overlay::read().control_center.shown;

    let wanted = match command {
        "show" => true,
        "hide" => false,
        _ => !shown,
    };

    if wanted != shown {
        Overlay::toggle_control_center();
    }

    String::from("ok")
}

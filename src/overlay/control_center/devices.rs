use amane::{
    Audio, AudioDevice, Button, Center, Column, End, Padding, Pointer, Rectangle, Row, ScrollArea,
    SpaceBetween, Start, Text, Weight, Widget, children,
};

use crate::audio::{self, Direction};
use crate::{fonts, theme::Theme};

const PADDING: f32 = 14.0;
const GAP: f32 = 10.0;
const HEADING: f32 = 20.0;
const ROW: f32 = 42.0;
const ROW_GAP: f32 = 4.0;
const BOOST_HEIGHT: f32 = 36.0;
const CHECK: &str = "󰄬";
const CONTROL_PADDING: Padding = Padding {
    top: 0.0,
    right: 10.0,
    bottom: 0.0,
    left: 10.0,
};

struct Devices<'a> {
    title: &'static str,
    list_id: &'static str,
    empty: &'static str,
    entries: &'a [AudioDevice],
    selected: Option<&'a str>,
    select: fn(String),
}

pub(super) fn view(
    state: &Audio,
    theme: &Theme,
    width: f32,
    height: f32,
    output_limit: u8,
    input_limit: u8,
) -> Rectangle {
    let inner_width = (width - 2.0 * PADDING).max(0.0);
    let inner_height = height - 2.0 * PADDING;
    let output = Devices {
        title: "Output",
        list_id: "control-audio-outputs",
        empty: "No output devices",
        entries: state.outputs(),
        selected: state.default_output(),
        select: Audio::set_default_output,
    };
    let input = Devices {
        title: "Microphone",
        list_id: "control-audio-inputs",
        empty: "No microphones",
        entries: state.inputs(),
        selected: state.default_input(),
        select: Audio::set_default_input,
    };

    let stacked = inner_width < 340.0;
    let (group_width, group_height) = if stacked {
        (inner_width, (inner_height - GAP) / 2.0)
    } else {
        ((inner_width - GAP) / 2.0, inner_height)
    };
    let groups = children![
        group(
            output,
            theme,
            group_width,
            group_height,
            Direction::Output,
            output_limit
        ),
        group(
            input,
            theme,
            group_width,
            group_height,
            Direction::Input,
            input_limit
        ),
    ];
    let card = Rectangle::new()
        .width(width)
        .height(height)
        .radius(super::CARD_RADIUS)
        .fill(theme.surface)
        .padding(PADDING);
    if stacked {
        card.child(Column::new(groups).gap(GAP))
    } else {
        card.child(Row::new(groups).gap(GAP))
    }
}

fn group(
    devices: Devices<'_>,
    theme: &Theme,
    width: f32,
    height: f32,
    direction: Direction,
    limit: u8,
) -> Column {
    let toggle_height = if height < 140.0 { 28.0 } else { BOOST_HEIGHT };
    Column::new(children![
        list(devices, theme, width, height - toggle_height - GAP),
        boost(theme, width, toggle_height, direction, limit),
    ])
    .gap(GAP)
}

fn list(devices: Devices<'_>, theme: &Theme, width: f32, height: f32) -> Column {
    let title = Rectangle::new()
        .width(width)
        .height(HEADING)
        .align_child(Start, Center)
        .child(
            Text::new(devices.title)
                .size(13.0)
                .font(fonts::BODY)
                .weight(Weight::SemiBold)
                .color(theme.text),
        );
    let list_height = height - HEADING - ROW_GAP;
    let area = Rectangle::new().width(width).height(list_height);
    let area = if devices.entries.is_empty() {
        area.align_child(Start, Center).child(
            Text::new(devices.empty)
                .size(12.0)
                .font(fonts::BODY)
                .color(theme.muted_text)
                .elide(),
        )
    } else {
        let mut entries: Vec<_> = devices.entries.iter().collect();
        entries.sort_by_key(|entry| (&entry.description, &entry.name));
        let rows = entries
            .into_iter()
            .map(|device| {
                Box::new(device_row(
                    device,
                    devices.selected == Some(device.name.as_str()),
                    devices.select,
                    theme,
                    width,
                )) as Box<dyn Widget>
            })
            .collect::<Vec<_>>();
        let total = ROW * rows.len() as f32 + ROW_GAP * rows.len().saturating_sub(1) as f32;
        let column = Column::new(rows).width(width).height(total).gap(ROW_GAP);
        area.child(ScrollArea::new(devices.list_id, column).height(list_height))
    };
    Column::new(children![title, area]).gap(ROW_GAP)
}

fn device_row(
    device: &AudioDevice,
    selected: bool,
    select: fn(String),
    theme: &Theme,
    width: f32,
) -> Rectangle {
    let label = device.port.as_deref().unwrap_or(&device.description);
    let name = device.name.clone();
    let text_width = (width - 38.0).max(0.0);
    let text = Text::new(label)
        .size(13.0)
        .font(fonts::BODY)
        .weight(Weight::SemiBold)
        .color(if selected { theme.accent } else { theme.text })
        .elide();
    let mut labels: Vec<Box<dyn Widget>> = vec![Box::new(text)];
    if device
        .port
        .as_deref()
        .is_some_and(|port| port != device.description)
    {
        labels.push(Box::new(
            Text::new(&device.description)
                .size(11.0)
                .font(fonts::BODY)
                .color(theme.secondary_text)
                .elide(),
        ));
    }
    let labels = Column::new(labels).width(text_width);
    let check = Rectangle::new()
        .width(14.0)
        .height(16.0)
        .align_child(End, Center)
        .child(
            Text::new(if selected { CHECK } else { "" })
                .size(13.0)
                .font(fonts::NERD)
                .tight()
                .color(theme.accent),
        );
    Rectangle::new()
        .width(width)
        .height(ROW)
        .radius(8.0)
        .fill(if selected {
            theme.selected_surface
        } else {
            theme.hover_surface
        })
        .padding(CONTROL_PADDING)
        .align_child(Start, Center)
        .cursor(Pointer)
        .on_click(move |button| {
            if button == Button::Left && !selected {
                select(name.clone());
            }
        })
        .child(Row::new(children![labels, check]).align(Center).gap(4.0))
}

fn boost(theme: &Theme, width: f32, height: f32, direction: Direction, limit: u8) -> Rectangle {
    let enabled = limit > audio::NORMAL_LIMIT;
    let title = match direction {
        Direction::Output => "Playback boost",
        Direction::Input => "Mic boost",
    };
    let switch = Rectangle::new()
        .width(40.0)
        .height(22.0)
        .radius(11.0)
        .fill(if enabled { theme.accent } else { theme.border })
        .child(
            Rectangle::new()
                .width(16.0)
                .height(16.0)
                .radius(8.0)
                .fill(if enabled { theme.on_accent } else { theme.text })
                .translate(if enabled { 21.0 } else { 3.0 }, 3.0),
        );
    let label = Rectangle::new()
        .width((width - 68.0).max(0.0))
        .height(height)
        .align_child(Start, Center)
        .child(
            Text::new(format!("{title} · {limit}% max"))
                .size(13.0)
                .font(fonts::BODY)
                .color(theme.text)
                .elide(),
        );
    Rectangle::new()
        .width(width)
        .height(height)
        .radius(10.0)
        .fill(theme.hover_surface)
        .padding(CONTROL_PADDING)
        .align_child(Start, Center)
        .cursor(Pointer)
        .on_click(move |button| {
            if button == Button::Left {
                direction.set_boost(!enabled);
            }
        })
        .child(
            Row::new(children![label, switch])
                .width((width - 20.0).max(0.0))
                .align(Center)
                .justify(SpaceBetween),
        )
}

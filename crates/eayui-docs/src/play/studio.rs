//! Playgrounds for the fader, key, meter, tape, flip board and bank card.

use super::{Knobs, play};
use crate::Msg;
use crate::catalog::ComponentId as Id;
use eayui_components::*;
use eayui_core::{NodeId, Rgba};

const METALS: [DeviceFinish; 4] = [
    DeviceFinish::Titanium,
    DeviceFinish::SpaceBlack,
    DeviceFinish::Silver,
    DeviceFinish::DesertGold,
];

pub(super) fn draw(k: &mut Knobs, id: Id) -> Option<NodeId> {
    Some(match id {
        Id::HardwareFader => {
            let value = k.num("value", 60.0, 0.0, 100.0);
            play!(k, HardwareFader::new(value).on_drag(k.drag("value"));
                length: num(200.0, 100.0, 300.0),
                steps: int(0, 0, 20),
                finish: pick(&METALS),
                lamp: flag(true),
                label: text("Main"),
                unit: text("%"),
                precision: int(0, 0, 2),
                readout: flag(true),
                disabled: flag(false))
        }
        Id::Keycap => {
            let label = k.text("label", "K");
            play!(k, Keycap::new(label).on_press(Msg::Press);
                second: text(""),
                width: num(1.0, 1.0, 4.0),
                size: num(120.0, 48.0, 180.0),
                lit: flag(true),
                down: flag(false),
                disabled: flag(false))
        }
        Id::VuMeter => {
            let level = k.num("level", 0.55, 0.0, 1.0);
            play!(k, VuMeter::new(level);
                kind: pick(&VuKind::ALL),
                size: num(280.0, 160.0, 360.0),
                peak: num(0.78, 0.4, 1.0),
                lit: flag(true),
                label: text("VU"))
        }
        Id::CassetteTape => {
            let playing = k.flag("playing", true);
            play!(k, CassetteTape::new(playing).on_toggle(k.toggle("playing"));
                kind: pick(&CassetteKind::ALL),
                progress: num(0.3, 0.0, 1.0),
                title: text("Copper Windows"),
                side: text("A"),
                size: num(340.0, 200.0, 420.0))
        }
        Id::FlipBoard => {
            let text = k.text("text", "12:45");
            let paper = FlipBoardStyle {
                flap: Some(Rgba::hex(0xF1EEE4)),
                ink: Some(Rgba::hex(0x1C1C20)),
            };
            k.note("text: change it to see the flaps fall");
            play!(k, FlipBoard::new(text);
                style: named(&[
                    ("Black", "FlipBoardStyle::default()", FlipBoardStyle::default()),
                    (
                        "Paper",
                        "FlipBoardStyle { flap: Some(Rgba::hex(0xF1EEE4)), ink: Some(Rgba::hex(0x1C1C20)) }",
                        paper,
                    ),
                ]),
                size: num(96.0, 40.0, 140.0),
                places: int(0, 0, 9),
                flip_ms: num(420.0, 100.0, 2000.0))
        }
        Id::BankCard => {
            let number = k.text("number", "4242");
            let holder = k.text("holder", "Ada Lindqvist");
            let flipped = k.flag("flipped", false);
            play!(k, BankCard::new(number, holder)
                    .flipped(flipped)
                    .on_flip(k.toggle("flipped"));
                bank: text("Northwind"),
                expires: text("09/29"),
                code: text(""),
                size: num(360.0, 220.0, 440.0))
        }
        _ => return None,
    })
}

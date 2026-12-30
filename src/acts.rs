//! Typed ACTS activator events.

use alloc::string::String;

use crate::message::{ActsEvent, InputNumber};

/// Which switcher bus an ACTS activator event describes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MixBus {
    /// Main program bus (`Input`, `InputMixN`).
    Program,
    /// Preview bus (`InputPreview`, `InputPreviewMixN`).
    Preview,
}

/// Parsed ACTS activator payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActivatorsData {
    Input(InputNumber, bool),
    InputMix2(InputNumber, bool),
    InputMix3(InputNumber, bool),
    InputMix4(InputNumber, bool),
    InputMix5(InputNumber, bool),
    InputMix6(InputNumber, bool),
    InputMix7(InputNumber, bool),
    InputMix8(InputNumber, bool),
    InputMix9(InputNumber, bool),
    InputMix10(InputNumber, bool),
    InputMix11(InputNumber, bool),
    InputMix12(InputNumber, bool),
    InputMix13(InputNumber, bool),
    InputMix14(InputNumber, bool),
    InputMix15(InputNumber, bool),
    InputMix16(InputNumber, bool),
    InputPreview(InputNumber, bool),
    InputPreviewMix2(InputNumber, bool),
    InputPreviewMix3(InputNumber, bool),
    InputPreviewMix4(InputNumber, bool),
    InputPreviewMix5(InputNumber, bool),
    InputPreviewMix6(InputNumber, bool),
    InputPreviewMix7(InputNumber, bool),
    InputPreviewMix8(InputNumber, bool),
    InputPreviewMix9(InputNumber, bool),
    InputPreviewMix10(InputNumber, bool),
    InputPreviewMix11(InputNumber, bool),
    InputPreviewMix12(InputNumber, bool),
    InputPreviewMix13(InputNumber, bool),
    InputPreviewMix14(InputNumber, bool),
    InputPreviewMix15(InputNumber, bool),
    InputPreviewMix16(InputNumber, bool),
    InputPlaying(InputNumber, bool),
    ReplayPlaying(bool),
    ReplayRecording(bool),
    ReplayCamera1(bool),
    ReplayCamera2(bool),
    ReplayCamera3(bool),
    ReplayCamera4(bool),
    ReplayCamera5(bool),
    ReplayCamera6(bool),
    ReplayCamera7(bool),
    ReplayCamera8(bool),
    ReplayChannelA(bool),
    ReplayChannelB(bool),
    ReplayChannelC(bool),
    ReplayChannelD(bool),
    Unknown {
        event: String,
        input: String,
        value: String,
    },
}

impl ActivatorsData {
    /// ACTS event name (for mix filtering).
    pub fn event_name(&self) -> &str {
        match self {
            Self::Input(_, _) => "Input",
            Self::InputMix2(_, _) => "InputMix2",
            Self::InputMix3(_, _) => "InputMix3",
            Self::InputMix4(_, _) => "InputMix4",
            Self::InputMix5(_, _) => "InputMix5",
            Self::InputMix6(_, _) => "InputMix6",
            Self::InputMix7(_, _) => "InputMix7",
            Self::InputMix8(_, _) => "InputMix8",
            Self::InputMix9(_, _) => "InputMix9",
            Self::InputMix10(_, _) => "InputMix10",
            Self::InputMix11(_, _) => "InputMix11",
            Self::InputMix12(_, _) => "InputMix12",
            Self::InputMix13(_, _) => "InputMix13",
            Self::InputMix14(_, _) => "InputMix14",
            Self::InputMix15(_, _) => "InputMix15",
            Self::InputMix16(_, _) => "InputMix16",
            Self::InputPreview(_, _) => "InputPreview",
            Self::InputPreviewMix2(_, _) => "InputPreviewMix2",
            Self::InputPreviewMix3(_, _) => "InputPreviewMix3",
            Self::InputPreviewMix4(_, _) => "InputPreviewMix4",
            Self::InputPreviewMix5(_, _) => "InputPreviewMix5",
            Self::InputPreviewMix6(_, _) => "InputPreviewMix6",
            Self::InputPreviewMix7(_, _) => "InputPreviewMix7",
            Self::InputPreviewMix8(_, _) => "InputPreviewMix8",
            Self::InputPreviewMix9(_, _) => "InputPreviewMix9",
            Self::InputPreviewMix10(_, _) => "InputPreviewMix10",
            Self::InputPreviewMix11(_, _) => "InputPreviewMix11",
            Self::InputPreviewMix12(_, _) => "InputPreviewMix12",
            Self::InputPreviewMix13(_, _) => "InputPreviewMix13",
            Self::InputPreviewMix14(_, _) => "InputPreviewMix14",
            Self::InputPreviewMix15(_, _) => "InputPreviewMix15",
            Self::InputPreviewMix16(_, _) => "InputPreviewMix16",
            Self::InputPlaying(_, _) => "InputPlaying",
            Self::ReplayPlaying(_) => "ReplayPlaying",
            Self::ReplayRecording(_) => "ReplayRecording",
            Self::ReplayCamera1(_) => "ReplayCamera1",
            Self::ReplayCamera2(_) => "ReplayCamera2",
            Self::ReplayCamera3(_) => "ReplayCamera3",
            Self::ReplayCamera4(_) => "ReplayCamera4",
            Self::ReplayCamera5(_) => "ReplayCamera5",
            Self::ReplayCamera6(_) => "ReplayCamera6",
            Self::ReplayCamera7(_) => "ReplayCamera7",
            Self::ReplayCamera8(_) => "ReplayCamera8",
            Self::ReplayChannelA(_) => "ReplayChannelA",
            Self::ReplayChannelB(_) => "ReplayChannelB",
            Self::ReplayChannelC(_) => "ReplayChannelC",
            Self::ReplayChannelD(_) => "ReplayChannelD",
            Self::Unknown { event, .. } => event,
        }
    }

    /// Input number when the event carries one (`Input`, `InputPreview`, mix variants, `InputPlaying`).
    pub fn input_number(&self) -> Option<InputNumber> {
        match self {
            Self::Input(n, _)
            | Self::InputMix2(n, _)
            | Self::InputMix3(n, _)
            | Self::InputMix4(n, _)
            | Self::InputMix5(n, _)
            | Self::InputMix6(n, _)
            | Self::InputMix7(n, _)
            | Self::InputMix8(n, _)
            | Self::InputMix9(n, _)
            | Self::InputMix10(n, _)
            | Self::InputMix11(n, _)
            | Self::InputMix12(n, _)
            | Self::InputMix13(n, _)
            | Self::InputMix14(n, _)
            | Self::InputMix15(n, _)
            | Self::InputMix16(n, _)
            | Self::InputPreview(n, _)
            | Self::InputPreviewMix2(n, _)
            | Self::InputPreviewMix3(n, _)
            | Self::InputPreviewMix4(n, _)
            | Self::InputPreviewMix5(n, _)
            | Self::InputPreviewMix6(n, _)
            | Self::InputPreviewMix7(n, _)
            | Self::InputPreviewMix8(n, _)
            | Self::InputPreviewMix9(n, _)
            | Self::InputPreviewMix10(n, _)
            | Self::InputPreviewMix11(n, _)
            | Self::InputPreviewMix12(n, _)
            | Self::InputPreviewMix13(n, _)
            | Self::InputPreviewMix14(n, _)
            | Self::InputPreviewMix15(n, _)
            | Self::InputPreviewMix16(n, _)
            | Self::InputPlaying(n, _) => Some(*n),
            _ => None,
        }
    }

    /// Boolean activator value when applicable.
    pub fn bool_value(&self) -> Option<bool> {
        match self {
            Self::Input(_, v)
            | Self::InputMix2(_, v)
            | Self::InputMix3(_, v)
            | Self::InputMix4(_, v)
            | Self::InputMix5(_, v)
            | Self::InputMix6(_, v)
            | Self::InputMix7(_, v)
            | Self::InputMix8(_, v)
            | Self::InputMix9(_, v)
            | Self::InputMix10(_, v)
            | Self::InputMix11(_, v)
            | Self::InputMix12(_, v)
            | Self::InputMix13(_, v)
            | Self::InputMix14(_, v)
            | Self::InputMix15(_, v)
            | Self::InputMix16(_, v)
            | Self::InputPreview(_, v)
            | Self::InputPreviewMix2(_, v)
            | Self::InputPreviewMix3(_, v)
            | Self::InputPreviewMix4(_, v)
            | Self::InputPreviewMix5(_, v)
            | Self::InputPreviewMix6(_, v)
            | Self::InputPreviewMix7(_, v)
            | Self::InputPreviewMix8(_, v)
            | Self::InputPreviewMix9(_, v)
            | Self::InputPreviewMix10(_, v)
            | Self::InputPreviewMix11(_, v)
            | Self::InputPreviewMix12(_, v)
            | Self::InputPreviewMix13(_, v)
            | Self::InputPreviewMix14(_, v)
            | Self::InputPreviewMix15(_, v)
            | Self::InputPreviewMix16(_, v)
            | Self::InputPlaying(_, v)
            | Self::ReplayPlaying(v)
            | Self::ReplayRecording(v)
            | Self::ReplayCamera1(v)
            | Self::ReplayCamera2(v)
            | Self::ReplayCamera3(v)
            | Self::ReplayCamera4(v)
            | Self::ReplayCamera5(v)
            | Self::ReplayCamera6(v)
            | Self::ReplayCamera7(v)
            | Self::ReplayCamera8(v)
            | Self::ReplayChannelA(v)
            | Self::ReplayChannelB(v)
            | Self::ReplayChannelC(v)
            | Self::ReplayChannelD(v) => Some(*v),
            Self::Unknown { value, .. } => parse_bool_value(value),
        }
    }

    /// Program/Preview event as `(bus, mix index, input, active)`.
    ///
    /// The mix index is zero-based: `0` is Main, `1..=15` are Mix 2..=16.
    /// Returns `None` for every variant that is not a Program or Preview
    /// event (`InputPlaying`, the Replay events and `Unknown`).
    pub fn mix_bus_event(&self) -> Option<(MixBus, u8, InputNumber, bool)> {
        let (bus, mix, input, active) = match self {
            Self::Input(n, v) => (MixBus::Program, 0, n, v),
            Self::InputMix2(n, v) => (MixBus::Program, 1, n, v),
            Self::InputMix3(n, v) => (MixBus::Program, 2, n, v),
            Self::InputMix4(n, v) => (MixBus::Program, 3, n, v),
            Self::InputMix5(n, v) => (MixBus::Program, 4, n, v),
            Self::InputMix6(n, v) => (MixBus::Program, 5, n, v),
            Self::InputMix7(n, v) => (MixBus::Program, 6, n, v),
            Self::InputMix8(n, v) => (MixBus::Program, 7, n, v),
            Self::InputMix9(n, v) => (MixBus::Program, 8, n, v),
            Self::InputMix10(n, v) => (MixBus::Program, 9, n, v),
            Self::InputMix11(n, v) => (MixBus::Program, 10, n, v),
            Self::InputMix12(n, v) => (MixBus::Program, 11, n, v),
            Self::InputMix13(n, v) => (MixBus::Program, 12, n, v),
            Self::InputMix14(n, v) => (MixBus::Program, 13, n, v),
            Self::InputMix15(n, v) => (MixBus::Program, 14, n, v),
            Self::InputMix16(n, v) => (MixBus::Program, 15, n, v),
            Self::InputPreview(n, v) => (MixBus::Preview, 0, n, v),
            Self::InputPreviewMix2(n, v) => (MixBus::Preview, 1, n, v),
            Self::InputPreviewMix3(n, v) => (MixBus::Preview, 2, n, v),
            Self::InputPreviewMix4(n, v) => (MixBus::Preview, 3, n, v),
            Self::InputPreviewMix5(n, v) => (MixBus::Preview, 4, n, v),
            Self::InputPreviewMix6(n, v) => (MixBus::Preview, 5, n, v),
            Self::InputPreviewMix7(n, v) => (MixBus::Preview, 6, n, v),
            Self::InputPreviewMix8(n, v) => (MixBus::Preview, 7, n, v),
            Self::InputPreviewMix9(n, v) => (MixBus::Preview, 8, n, v),
            Self::InputPreviewMix10(n, v) => (MixBus::Preview, 9, n, v),
            Self::InputPreviewMix11(n, v) => (MixBus::Preview, 10, n, v),
            Self::InputPreviewMix12(n, v) => (MixBus::Preview, 11, n, v),
            Self::InputPreviewMix13(n, v) => (MixBus::Preview, 12, n, v),
            Self::InputPreviewMix14(n, v) => (MixBus::Preview, 13, n, v),
            Self::InputPreviewMix15(n, v) => (MixBus::Preview, 14, n, v),
            Self::InputPreviewMix16(n, v) => (MixBus::Preview, 15, n, v),
            _ => return None,
        };
        Some((bus, mix, *input, *active))
    }
}

fn parse_input_number(s: &str) -> InputNumber {
    s.trim().parse().unwrap_or(0)
}

fn parse_bool_value(s: &str) -> Option<bool> {
    match s.trim() {
        "1" => Some(true),
        "0" => Some(false),
        _ => None,
    }
}

fn parse_input_bool(event: &str, input: &str, value: &str) -> Option<ActivatorsData> {
    let n = parse_input_number(input);
    let v = parse_bool_value(value)?;
    Some(match event {
        "Input" => ActivatorsData::Input(n, v),
        "InputMix2" => ActivatorsData::InputMix2(n, v),
        "InputMix3" => ActivatorsData::InputMix3(n, v),
        "InputMix4" => ActivatorsData::InputMix4(n, v),
        "InputMix5" => ActivatorsData::InputMix5(n, v),
        "InputMix6" => ActivatorsData::InputMix6(n, v),
        "InputMix7" => ActivatorsData::InputMix7(n, v),
        "InputMix8" => ActivatorsData::InputMix8(n, v),
        "InputMix9" => ActivatorsData::InputMix9(n, v),
        "InputMix10" => ActivatorsData::InputMix10(n, v),
        "InputMix11" => ActivatorsData::InputMix11(n, v),
        "InputMix12" => ActivatorsData::InputMix12(n, v),
        "InputMix13" => ActivatorsData::InputMix13(n, v),
        "InputMix14" => ActivatorsData::InputMix14(n, v),
        "InputMix15" => ActivatorsData::InputMix15(n, v),
        "InputMix16" => ActivatorsData::InputMix16(n, v),
        "InputPreview" => ActivatorsData::InputPreview(n, v),
        "InputPreviewMix2" => ActivatorsData::InputPreviewMix2(n, v),
        "InputPreviewMix3" => ActivatorsData::InputPreviewMix3(n, v),
        "InputPreviewMix4" => ActivatorsData::InputPreviewMix4(n, v),
        "InputPreviewMix5" => ActivatorsData::InputPreviewMix5(n, v),
        "InputPreviewMix6" => ActivatorsData::InputPreviewMix6(n, v),
        "InputPreviewMix7" => ActivatorsData::InputPreviewMix7(n, v),
        "InputPreviewMix8" => ActivatorsData::InputPreviewMix8(n, v),
        "InputPreviewMix9" => ActivatorsData::InputPreviewMix9(n, v),
        "InputPreviewMix10" => ActivatorsData::InputPreviewMix10(n, v),
        "InputPreviewMix11" => ActivatorsData::InputPreviewMix11(n, v),
        "InputPreviewMix12" => ActivatorsData::InputPreviewMix12(n, v),
        "InputPreviewMix13" => ActivatorsData::InputPreviewMix13(n, v),
        "InputPreviewMix14" => ActivatorsData::InputPreviewMix14(n, v),
        "InputPreviewMix15" => ActivatorsData::InputPreviewMix15(n, v),
        "InputPreviewMix16" => ActivatorsData::InputPreviewMix16(n, v),
        "InputPlaying" => ActivatorsData::InputPlaying(n, v),
        _ => return None,
    })
}

/// Parse raw ACTS fields into a typed variant.
pub fn parse_activators_data(acts: &ActsEvent) -> ActivatorsData {
    let event = acts.event.as_str();
    let value = acts.value.as_str();

    if let Some(data) = parse_input_bool(event, acts.input.as_str(), value) {
        return data;
    }

    if let Some(v) = parse_bool_value(value) {
        return match event {
            "ReplayPlaying" => ActivatorsData::ReplayPlaying(v),
            "ReplayRecording" => ActivatorsData::ReplayRecording(v),
            "ReplayCamera1" => ActivatorsData::ReplayCamera1(v),
            "ReplayCamera2" => ActivatorsData::ReplayCamera2(v),
            "ReplayCamera3" => ActivatorsData::ReplayCamera3(v),
            "ReplayCamera4" => ActivatorsData::ReplayCamera4(v),
            "ReplayCamera5" => ActivatorsData::ReplayCamera5(v),
            "ReplayCamera6" => ActivatorsData::ReplayCamera6(v),
            "ReplayCamera7" => ActivatorsData::ReplayCamera7(v),
            "ReplayCamera8" => ActivatorsData::ReplayCamera8(v),
            "ReplayChannelA" => ActivatorsData::ReplayChannelA(v),
            "ReplayChannelB" => ActivatorsData::ReplayChannelB(v),
            "ReplayChannelC" => ActivatorsData::ReplayChannelC(v),
            "ReplayChannelD" => ActivatorsData::ReplayChannelD(v),
            _ => ActivatorsData::Unknown {
                event: acts.event.clone(),
                input: acts.input.clone(),
                value: acts.value.clone(),
            },
        };
    }

    ActivatorsData::Unknown {
        event: acts.event.clone(),
        input: acts.input.clone(),
        value: acts.value.clone(),
    }
}

#[cfg(all(test, feature = "std"))]
mod tests {
    use super::*;
    use crate::message::ActsEvent;

    #[test]
    fn parse_replay_camera() {
        let acts = ActsEvent {
            event: "ReplayCamera3".into(),
            input: "".into(),
            value: "1".into(),
        };
        assert_eq!(
            parse_activators_data(&acts),
            ActivatorsData::ReplayCamera3(true)
        );
    }

    #[test]
    fn mix_bus_event_covers_all_program_and_preview_variants() {
        use MixBus::{Preview, Program};

        let cases: [(ActivatorsData, MixBus, u8); 32] = [
            (ActivatorsData::Input(7, true), Program, 0),
            (ActivatorsData::InputMix2(8, false), Program, 1),
            (ActivatorsData::InputMix3(9, true), Program, 2),
            (ActivatorsData::InputMix4(10, false), Program, 3),
            (ActivatorsData::InputMix5(11, true), Program, 4),
            (ActivatorsData::InputMix6(12, false), Program, 5),
            (ActivatorsData::InputMix7(13, true), Program, 6),
            (ActivatorsData::InputMix8(14, false), Program, 7),
            (ActivatorsData::InputMix9(15, true), Program, 8),
            (ActivatorsData::InputMix10(16, false), Program, 9),
            (ActivatorsData::InputMix11(17, true), Program, 10),
            (ActivatorsData::InputMix12(18, false), Program, 11),
            (ActivatorsData::InputMix13(19, true), Program, 12),
            (ActivatorsData::InputMix14(20, false), Program, 13),
            (ActivatorsData::InputMix15(21, true), Program, 14),
            (ActivatorsData::InputMix16(22, false), Program, 15),
            (ActivatorsData::InputPreview(23, true), Preview, 0),
            (ActivatorsData::InputPreviewMix2(24, false), Preview, 1),
            (ActivatorsData::InputPreviewMix3(25, true), Preview, 2),
            (ActivatorsData::InputPreviewMix4(26, false), Preview, 3),
            (ActivatorsData::InputPreviewMix5(27, true), Preview, 4),
            (ActivatorsData::InputPreviewMix6(28, false), Preview, 5),
            (ActivatorsData::InputPreviewMix7(29, true), Preview, 6),
            (ActivatorsData::InputPreviewMix8(30, false), Preview, 7),
            (ActivatorsData::InputPreviewMix9(31, true), Preview, 8),
            (ActivatorsData::InputPreviewMix10(32, false), Preview, 9),
            (ActivatorsData::InputPreviewMix11(33, true), Preview, 10),
            (ActivatorsData::InputPreviewMix12(34, false), Preview, 11),
            (ActivatorsData::InputPreviewMix13(35, true), Preview, 12),
            (ActivatorsData::InputPreviewMix14(36, false), Preview, 13),
            (ActivatorsData::InputPreviewMix15(37, true), Preview, 14),
            (ActivatorsData::InputPreviewMix16(38, false), Preview, 15),
        ];

        for (event, bus, mix) in cases {
            let input = event.input_number().expect("input number");
            let active = event.bool_value().expect("bool value");
            assert_eq!(
                event.mix_bus_event(),
                Some((bus, mix, input, active)),
                "{event:?}"
            );
        }

        // Pin the whole tuple for the first and last variants.
        assert_eq!(
            ActivatorsData::Input(7, true).mix_bus_event(),
            Some((Program, 0, 7, true))
        );
        assert_eq!(
            ActivatorsData::InputPreviewMix16(3010, false).mix_bus_event(),
            Some((Preview, 15, 3010, false))
        );
    }

    #[test]
    fn mix_bus_event_ignores_non_bus_variants() {
        let others = [
            ActivatorsData::InputPlaying(1, true),
            ActivatorsData::ReplayPlaying(true),
            ActivatorsData::ReplayRecording(false),
            ActivatorsData::ReplayCamera1(true),
            ActivatorsData::ReplayCamera2(false),
            ActivatorsData::ReplayCamera3(true),
            ActivatorsData::ReplayCamera4(false),
            ActivatorsData::ReplayCamera5(true),
            ActivatorsData::ReplayCamera6(false),
            ActivatorsData::ReplayCamera7(true),
            ActivatorsData::ReplayCamera8(false),
            ActivatorsData::ReplayChannelA(true),
            ActivatorsData::ReplayChannelB(false),
            ActivatorsData::ReplayChannelC(true),
            ActivatorsData::ReplayChannelD(false),
            ActivatorsData::Unknown {
                event: "InputTally".into(),
                input: "1".into(),
                value: "1".into(),
            },
        ];
        for event in others {
            assert_eq!(event.mix_bus_event(), None, "{event:?}");
        }
    }
}

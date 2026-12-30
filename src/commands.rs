//! Typed vMix `FUNCTION` shortcut builders.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Write;

use crate::acts::MixBus;
use crate::message::VmixCommand;

/// Key-value query parameters for a vMix FUNCTION command (`Key=Value` pairs).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FunctionQuery {
    pairs: Vec<(String, String)>,
}

impl FunctionQuery {
    pub fn new() -> Self {
        Self { pairs: Vec::new() }
    }

    pub fn with(mut self, key: impl Into<String>, value: impl core::fmt::Display) -> Self {
        self.insert(key, value);
        self
    }

    pub fn insert(&mut self, key: impl Into<String>, value: impl core::fmt::Display) {
        let mut v = String::new();
        let _ = write!(&mut v, "{value}");
        self.pairs.push((key.into(), v));
    }

    pub fn is_empty(&self) -> bool {
        self.pairs.is_empty()
    }

    pub fn encode(self) -> String {
        let mut out = String::new();
        for (i, (key, value)) in self.pairs.into_iter().enumerate() {
            if i > 0 {
                out.push(' ');
            }
            let _ = write!(&mut out, "{key}={value}");
        }
        out
    }
}

/// Send a vMix FUNCTION command with query parameters built from a map.
pub fn function(function_name: impl Into<String>, queries: FunctionQuery) -> VmixCommand {
    let query = if queries.is_empty() {
        None
    } else {
        Some(queries.encode())
    };
    VmixCommand::function(function_name, query)
}

/// Send a vMix FUNCTION command with a pre-built query string.
pub fn function_raw(
    function_name: impl Into<String>,
    query: Option<impl Into<String>>,
) -> VmixCommand {
    VmixCommand::function(function_name, query.map(Into::into))
}

pub fn cut() -> VmixCommand {
    function("Cut", FunctionQuery::new())
}

pub fn fade(duration_ms: u16) -> VmixCommand {
    function("Fade", FunctionQuery::new().with("Duration", duration_ms))
}

pub fn preview_input(input: u16) -> VmixCommand {
    function("PreviewInput", FunctionQuery::new().with("Input", input))
}

pub fn cut_direct(input: u16) -> VmixCommand {
    function("CutDirect", FunctionQuery::new().with("Input", input))
}

pub fn cut_with_mix(mix_query: Option<&str>) -> VmixCommand {
    function_raw("Cut", mix_query.map(String::from))
}

pub fn cut_direct_with_query(query: Option<&str>) -> VmixCommand {
    function_raw("CutDirect", query.map(String::from))
}

pub fn auto_transition(name: &str, query: &str) -> VmixCommand {
    function_raw(name, Some(String::from(query)))
}

pub fn acts_input() -> VmixCommand {
    VmixCommand::acts("Input")
}

pub fn acts_input_preview() -> VmixCommand {
    VmixCommand::acts("InputPreview")
}

/// ACTS subscription for one Program/Preview bus of a Mix.
///
/// `mix_index_0_based` is `0` for Main and `1..=15` for Mix 2..=16. Values
/// outside that range (`>= 16`) return `None`, since vMix has no such mix.
/// The event names match the ones [`ActivatorsData::mix_bus_event`](crate::acts::ActivatorsData::mix_bus_event)
/// decodes.
pub fn acts_mix_bus(bus: MixBus, mix_index_0_based: u8) -> Option<VmixCommand> {
    if mix_index_0_based >= 16 {
        return None;
    }
    let event = match bus {
        MixBus::Program if mix_index_0_based == 0 => String::from("Input"),
        MixBus::Preview if mix_index_0_based == 0 => String::from("InputPreview"),
        MixBus::Program => format!("InputMix{}", u16::from(mix_index_0_based) + 1),
        MixBus::Preview => format!("InputPreviewMix{}", u16::from(mix_index_0_based) + 1),
    };
    Some(VmixCommand::acts(event))
}

pub fn xmltext_path(path: &str) -> VmixCommand {
    VmixCommand::xmltext(path)
}

pub fn xmltext_mix_root(mix_bracket_index: u8) -> VmixCommand {
    let mut path = String::new();
    let _ = write!(&mut path, "vmix/mix[{mix_bracket_index}]");
    VmixCommand::xmltext(path)
}

pub fn xmltext_mix_preview(mix_bracket_index: u8) -> VmixCommand {
    let mut path = String::new();
    let _ = write!(&mut path, "vmix/mix[{mix_bracket_index}]/preview");
    VmixCommand::xmltext(path)
}

pub fn xmltext_mix_active(mix_bracket_index: u8) -> VmixCommand {
    let mut path = String::new();
    let _ = write!(&mut path, "vmix/mix[{mix_bracket_index}]/active");
    VmixCommand::xmltext(path)
}

pub fn subscribe_tally() -> VmixCommand {
    VmixCommand::subscribe("TALLY")
}

pub fn subscribe_acts() -> VmixCommand {
    VmixCommand::subscribe("ACTS")
}

pub fn replay_select_first_event() -> VmixCommand {
    function("ReplaySelectFirstEvent", FunctionQuery::new())
}

pub fn replay_select_previous_event() -> VmixCommand {
    function("ReplaySelectPreviousEvent", FunctionQuery::new())
}

pub fn replay_select_last_event() -> VmixCommand {
    function("ReplaySelectLastEvent", FunctionQuery::new())
}

pub fn replay_select_next_event() -> VmixCommand {
    function("ReplaySelectNextEvent", FunctionQuery::new())
}

pub fn replay_select_channel_a() -> VmixCommand {
    function("ReplaySelectChannelA", FunctionQuery::new())
}

pub fn replay_select_channel_b() -> VmixCommand {
    function("ReplaySelectChannelB", FunctionQuery::new())
}

pub fn replay_select_channel_c() -> VmixCommand {
    function("ReplaySelectChannelC", FunctionQuery::new())
}

pub fn replay_select_channel_d() -> VmixCommand {
    function("ReplaySelectChannelD", FunctionQuery::new())
}

pub fn replay_jump_to_selected_in_point() -> VmixCommand {
    function("ReplayJumpToSelectedInPoint", FunctionQuery::new())
}

pub fn replay_jump_to_selected_out_point() -> VmixCommand {
    function("ReplayJumpToSelectedOutPoint", FunctionQuery::new())
}

pub fn replay_play() -> VmixCommand {
    function("ReplayPlay", FunctionQuery::new())
}

pub fn replay_pause() -> VmixCommand {
    function("ReplayPause", FunctionQuery::new())
}

pub fn replay_play_all_events() -> VmixCommand {
    function("ReplayPlayAllEvents", FunctionQuery::new())
}

pub fn replay_start_recording() -> VmixCommand {
    function("ReplayStartRecording", FunctionQuery::new())
}

pub fn replay_stop_recording() -> VmixCommand {
    function("ReplayStopRecording", FunctionQuery::new())
}

pub fn replay_selected_event_single_camera_on(query: &str) -> VmixCommand {
    function_raw(
        "ReplaySelectedEventSingleCameraOn",
        Some(String::from(query)),
    )
}

pub fn replay_camera(n: u8) -> VmixCommand {
    let name = match n {
        1 => "ReplayCamera1",
        2 => "ReplayCamera2",
        3 => "ReplayCamera3",
        4 => "ReplayCamera4",
        5 => "ReplayCamera5",
        6 => "ReplayCamera6",
        7 => "ReplayCamera7",
        8 => "ReplayCamera8",
        _ => "ReplayCamera1",
    };
    function(name, FunctionQuery::new())
}

pub fn replay_mark_in() -> VmixCommand {
    function("ReplayMarkIn", FunctionQuery::new())
}

pub fn replay_mark_out() -> VmixCommand {
    function("ReplayMarkOut", FunctionQuery::new())
}

pub fn replay_update_selected_in_point() -> VmixCommand {
    function("ReplayUpdateSelectedInPoint", FunctionQuery::new())
}

pub fn replay_update_selected_out_point() -> VmixCommand {
    function("ReplayUpdateSelectedOutPoint", FunctionQuery::new())
}

pub fn replay_jump_to_now() -> VmixCommand {
    function("ReplayJumpToNow", FunctionQuery::new())
}

pub fn replay_duplicate_selected_event() -> VmixCommand {
    function("ReplayDuplicateSelectedEvent", FunctionQuery::new())
}

pub fn replay_copy_selected_event() -> VmixCommand {
    function("ReplayCopySelectedEvent", FunctionQuery::new())
}

pub fn replay_delete_selected_event() -> VmixCommand {
    function("ReplayDeleteSelectedEvent", FunctionQuery::new())
}

pub fn replay_jump_frames(query: &str) -> VmixCommand {
    function_raw("ReplayJumpFrames", Some(String::from(query)))
}

pub fn replay_set_speed(query: &str) -> VmixCommand {
    function_raw("ReplaySetSpeed", Some(String::from(query)))
}

pub fn script_start(script_name: impl Into<String>) -> VmixCommand {
    function(
        "ScriptStart",
        FunctionQuery::new().with("Value", script_name.into()),
    )
}

/// Build `Input=<n>` query string.
pub fn query_input(input: u16) -> String {
    FunctionQuery::new().with("Input", input).encode()
}

/// Build `Duration=<ms>` query string.
pub fn query_duration(duration_ms: u16) -> String {
    FunctionQuery::new().with("Duration", duration_ms).encode()
}

/// Build `Value=<i16>` query string.
pub fn query_value_i16(v: i16) -> String {
    FunctionQuery::new().with("Value", v).encode()
}

/// Build `Value=0.0` … `Value=1.0` speed query from 0..=1000.
pub fn query_replay_speed_from_tbar(raw: u16) -> String {
    FunctionQuery::new()
        .with("Value", format!("{:.3}", (raw.min(1000) as f32) / 1000.0))
        .encode()
}

/// Append `Mix=N` to a query buffer when mix index is non-zero (vMix TCP mix parameter).
pub fn append_mix_query(base: &mut String, mix_vmix_query: Option<u8>) {
    if let Some(m) = mix_vmix_query {
        if !base.is_empty() {
            base.push(' ');
        }
        let _ = write!(base, "Mix={m}");
    }
}

#[cfg(all(test, feature = "std"))]
mod tests {
    use super::*;
    use crate::message::encode;

    #[test]
    fn function_query_encodes_multiple_pairs() {
        let q = FunctionQuery::new().with("Input", 3).with("Duration", 200);
        assert_eq!(q.encode(), "Input=3 Duration=200");
    }

    #[test]
    fn cut_uses_function_mapper() {
        assert_eq!(encode(&cut()), b"FUNCTION Cut\r\n");
    }

    #[test]
    fn fade_uses_function_mapper() {
        assert_eq!(encode(&fade(200)), b"FUNCTION Fade Duration=200\r\n");
    }

    #[test]
    fn script_start_uses_value_query() {
        assert_eq!(
            encode(&script_start("MyScript")),
            b"FUNCTION ScriptStart Value=MyScript\r\n"
        );
    }

    #[test]
    fn acts_mix_bus_encodes_all_16_mixes_for_both_buses() {
        use crate::acts::MixBus;

        for mix in 0..16u8 {
            let suffix = if mix == 0 {
                String::new()
            } else {
                format!("Mix{}", u16::from(mix) + 1)
            };
            let program = acts_mix_bus(MixBus::Program, mix).expect("program");
            assert_eq!(
                encode(&program),
                format!("ACTS Input{suffix}\r\n").into_bytes(),
                "program mix index {mix}"
            );
            let preview = acts_mix_bus(MixBus::Preview, mix).expect("preview");
            assert_eq!(
                encode(&preview),
                format!("ACTS InputPreview{suffix}\r\n").into_bytes(),
                "preview mix index {mix}"
            );
        }

        assert_eq!(acts_mix_bus(MixBus::Program, 16), None);
        assert_eq!(acts_mix_bus(MixBus::Preview, 16), None);
        assert_eq!(acts_mix_bus(MixBus::Program, 255), None);
        assert_eq!(acts_mix_bus(MixBus::Preview, 255), None);
    }

    #[test]
    fn acts_mix_bus_matches_existing_main_helpers() {
        use crate::acts::MixBus;

        assert_eq!(acts_mix_bus(MixBus::Program, 0), Some(acts_input()));
        assert_eq!(acts_mix_bus(MixBus::Preview, 0), Some(acts_input_preview()));
        assert_eq!(
            encode(&acts_mix_bus(MixBus::Program, 1).unwrap()),
            b"ACTS InputMix2\r\n"
        );
        assert_eq!(
            encode(&acts_mix_bus(MixBus::Preview, 15).unwrap()),
            b"ACTS InputPreviewMix16\r\n"
        );
    }
}

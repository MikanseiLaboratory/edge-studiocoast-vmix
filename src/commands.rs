//! Typed vMix `FUNCTION` shortcut builders for Iryx panel firmware.

use alloc::string::String;
use core::fmt::Write;

use crate::message::VmixCommand;

// --- SW00 switcher ---

pub fn cut() -> VmixCommand {
    VmixCommand::function("Cut", None)
}

pub fn fade(duration_ms: u16) -> VmixCommand {
    let query = format_duration(duration_ms);
    VmixCommand::function("Fade", Some(query))
}

pub fn preview_input(input: u16) -> VmixCommand {
    VmixCommand::function("PreviewInput", Some(format_input(input)))
}

pub fn cut_direct(input: u16) -> VmixCommand {
    VmixCommand::function("CutDirect", Some(format_input(input)))
}

// --- TC00 transition ---

pub fn cut_with_mix(mix_query: Option<&str>) -> VmixCommand {
    VmixCommand::function("Cut", mix_query.map(String::from))
}

pub fn cut_direct_with_query(query: Option<&str>) -> VmixCommand {
    VmixCommand::function("CutDirect", query.map(String::from))
}

pub fn auto_transition(name: &str, query: &str) -> VmixCommand {
    VmixCommand::function(name, Some(String::from(query)))
}

pub fn function_named(name: &str, query: Option<&str>) -> VmixCommand {
    VmixCommand::function(name, query.map(String::from))
}

pub fn acts_input() -> VmixCommand {
    VmixCommand::acts("Input")
}

pub fn acts_input_preview() -> VmixCommand {
    VmixCommand::acts("InputPreview")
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

// --- RP00 replay ---

pub fn replay_select_first_event() -> VmixCommand {
    VmixCommand::function("ReplaySelectFirstEvent", None)
}

pub fn replay_select_previous_event() -> VmixCommand {
    VmixCommand::function("ReplaySelectPreviousEvent", None)
}

pub fn replay_select_last_event() -> VmixCommand {
    VmixCommand::function("ReplaySelectLastEvent", None)
}

pub fn replay_select_next_event() -> VmixCommand {
    VmixCommand::function("ReplaySelectNextEvent", None)
}

pub fn replay_select_channel_a() -> VmixCommand {
    VmixCommand::function("ReplaySelectChannelA", None)
}

pub fn replay_select_channel_b() -> VmixCommand {
    VmixCommand::function("ReplaySelectChannelB", None)
}

pub fn replay_select_channel_c() -> VmixCommand {
    VmixCommand::function("ReplaySelectChannelC", None)
}

pub fn replay_select_channel_d() -> VmixCommand {
    VmixCommand::function("ReplaySelectChannelD", None)
}

pub fn replay_jump_to_selected_in_point() -> VmixCommand {
    VmixCommand::function("ReplayJumpToSelectedInPoint", None)
}

pub fn replay_jump_to_selected_out_point() -> VmixCommand {
    VmixCommand::function("ReplayJumpToSelectedOutPoint", None)
}

pub fn replay_play() -> VmixCommand {
    VmixCommand::function("ReplayPlay", None)
}

pub fn replay_pause() -> VmixCommand {
    VmixCommand::function("ReplayPause", None)
}

pub fn replay_play_all_events() -> VmixCommand {
    VmixCommand::function("ReplayPlayAllEvents", None)
}

pub fn replay_start_recording() -> VmixCommand {
    VmixCommand::function("ReplayStartRecording", None)
}

pub fn replay_stop_recording() -> VmixCommand {
    VmixCommand::function("ReplayStopRecording", None)
}

pub fn replay_selected_event_single_camera_on(query: &str) -> VmixCommand {
    VmixCommand::function("ReplaySelectedEventSingleCameraOn", Some(String::from(query)))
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
    VmixCommand::function(name, None)
}

pub fn replay_mark_in() -> VmixCommand {
    VmixCommand::function("ReplayMarkIn", None)
}

pub fn replay_mark_out() -> VmixCommand {
    VmixCommand::function("ReplayMarkOut", None)
}

pub fn replay_update_selected_in_point() -> VmixCommand {
    VmixCommand::function("ReplayUpdateSelectedInPoint", None)
}

pub fn replay_update_selected_out_point() -> VmixCommand {
    VmixCommand::function("ReplayUpdateSelectedOutPoint", None)
}

pub fn replay_jump_to_now() -> VmixCommand {
    VmixCommand::function("ReplayJumpToNow", None)
}

pub fn replay_duplicate_selected_event() -> VmixCommand {
    VmixCommand::function("ReplayDuplicateSelectedEvent", None)
}

pub fn replay_copy_selected_event() -> VmixCommand {
    VmixCommand::function("ReplayCopySelectedEvent", None)
}

pub fn replay_delete_selected_event() -> VmixCommand {
    VmixCommand::function("ReplayDeleteSelectedEvent", None)
}

pub fn replay_jump_frames(query: &str) -> VmixCommand {
    VmixCommand::function("ReplayJumpFrames", Some(String::from(query)))
}

pub fn replay_set_speed(query: &str) -> VmixCommand {
    VmixCommand::function("ReplaySetSpeed", Some(String::from(query)))
}

pub fn script_start_user_script(n: u8) -> VmixCommand {
    let mut q = String::new();
    let _ = write!(&mut q, "Value=Iryx_RP00_UserScript{n}");
    VmixCommand::function("ScriptStart", Some(q))
}

fn format_input(input: u16) -> String {
    let mut q = String::from("Input=");
    let _ = write!(&mut q, "{input}");
    q
}

fn format_duration(duration_ms: u16) -> String {
    let mut q = String::from("Duration=");
    let _ = write!(&mut q, "{duration_ms}");
    q
}

/// Build `Input=<n>` query string.
pub fn query_input(input: u16) -> String {
    format_input(input)
}

/// Build `Duration=<ms>` query string.
pub fn query_duration(duration_ms: u16) -> String {
    format_duration(duration_ms)
}

/// Build `Value=<i16>` query string.
pub fn query_value_i16(v: i16) -> String {
    let mut q = String::new();
    let _ = write!(&mut q, "Value={v}");
    q
}

/// Build `Value=0.0` … `Value=1.0` speed query from 0..=1000.
pub fn query_replay_speed_from_tbar(raw: u16) -> String {
    let mut q = String::new();
    let _ = write!(
        &mut q,
        "Value={:.3}",
        (raw.min(1000) as f32) / 1000.0
    );
    q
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

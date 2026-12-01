// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah and ClipCut contributors
//! Creator All-Rounder Pro Tools:
//! 1. Timeline Markers & YouTube Chapters (`M`, `[`, `]`)
//! 2. In / Out Loop Range & Loop Playback (`I`, `O`, `Shift+L`)
//! 3. Auto-Cut Silence (Smart Jump-Cut)
//! 4. Copy & Paste Clip Attributes (`Ctrl+Shift+C`, `Ctrl+Shift+V`)
//! 5. Ripple Close All Gaps
//! 6. Track Select Forward (`A`)
//! 7. Quick Fades & Crossfade All Cuts
//! 8. Clip Color Tags (7 colors + Default)
//! 9. Preview Safe Zones, Rule-of-Thirds & 9:16 Vertical Crop Guides
//! 10. Picture-in-Picture & Split-Screen Layouts

use std::collections::{BTreeMap, HashMap};

use concat_project::model::{Framing, KeyEase, KeyProperty, SpeedPoint, TextCase, VideoSettings};
use serde::{Deserialize, Serialize};

use super::*;

const TOOLS_META_FILE: &str = "clipcut-tools.json";

/// Metadata for one entry in the `Ctrl+K` Quick Command Palette & Pro Tools Hub.
pub struct ProToolSpec {
    pub id: &'static str,
    /// `1` Timeline & Cutting, `2` Speed & Rhythm, `3` Visual & Motion,
    /// `4` Audio & Voice, `5` Titles, Color & Workflow.
    pub category: i32,
    pub glyph: Glyph,
}

/// Complete searchable catalog of all 40+ Creator Pro Tools (10 existing + 30 new).
pub const PRO_TOOL_CATALOG: &[ProToolSpec] = &[
    // ── Category 1: Timeline & Cutting ──
    ProToolSpec { id: "split-all-tracks", category: 1, glyph: Glyph::Split },
    ProToolSpec { id: "ripple-trim-head", category: 1, glyph: Glyph::DeleteLeft },
    ProToolSpec { id: "ripple-trim-tail", category: 1, glyph: Glyph::DeleteRight },
    ProToolSpec { id: "ripple-delete", category: 1, glyph: Glyph::Trash },
    ProToolSpec { id: "select-forward", category: 1, glyph: Glyph::SkipForward },
    ProToolSpec { id: "select-backward", category: 1, glyph: Glyph::SkipBack },
    ProToolSpec { id: "duplicate-append", category: 1, glyph: Glyph::Copy },
    ProToolSpec { id: "close-gaps", category: 1, glyph: Glyph::Fold },
    ProToolSpec { id: "marker-toggle", category: 1, glyph: Glyph::Keyframe },
    ProToolSpec { id: "marker-prev", category: 1, glyph: Glyph::SkipBack },
    ProToolSpec { id: "marker-next", category: 1, glyph: Glyph::SkipForward },
    ProToolSpec { id: "marker-copy-chapters", category: 1, glyph: Glyph::Copy },
    ProToolSpec { id: "marker-clear", category: 1, glyph: Glyph::Trash },
    ProToolSpec { id: "loop-toggle", category: 1, glyph: Glyph::Reverse },
    ProToolSpec { id: "loop-in", category: 1, glyph: Glyph::StepBack },
    ProToolSpec { id: "loop-out", category: 1, glyph: Glyph::StepForward },
    ProToolSpec { id: "loop-clear", category: 1, glyph: Glyph::Close },
    // ── Category 2: Speed & Rhythm ──
    ProToolSpec { id: "speed-half", category: 2, glyph: Glyph::SpeedConstant },
    ProToolSpec { id: "speed-double", category: 2, glyph: Glyph::SpeedConstant },
    ProToolSpec { id: "speed-quad", category: 2, glyph: Glyph::SpeedConstant },
    ProToolSpec { id: "speed-ramp-hero", category: 2, glyph: Glyph::SpeedCurve },
    ProToolSpec { id: "speed-ramp-burst", category: 2, glyph: Glyph::SpeedCurve },
    ProToolSpec { id: "speed-reset", category: 2, glyph: Glyph::Reset },
    // ── Category 3: Visual, Motion & Framing ──
    ProToolSpec { id: "punch-in-zoom", category: 3, glyph: Glyph::Fit },
    ProToolSpec { id: "ken-burns-in", category: 3, glyph: Glyph::Curves },
    ProToolSpec { id: "ken-burns-out", category: 3, glyph: Glyph::Curves },
    ProToolSpec { id: "impact-shake-flash", category: 3, glyph: Glyph::Sparkle },
    ProToolSpec { id: "cinematic-letterbox", category: 3, glyph: Glyph::Frame },
    ProToolSpec { id: "smart-vertical-reframe", category: 3, glyph: Glyph::Frame },
    ProToolSpec { id: "crossfade-all", category: 3, glyph: Glyph::Transition },
    ProToolSpec { id: "guides-cycle", category: 3, glyph: Glyph::Frame },
    ProToolSpec { id: "pip-tr", category: 3, glyph: Glyph::Frame },
    // ── Category 4: Audio & Voice Polish ──
    ProToolSpec { id: "auto-cut-silence", category: 4, glyph: Glyph::Razor },
    ProToolSpec { id: "voice-enhancer", category: 4, glyph: Glyph::Mic },
    ProToolSpec { id: "auto-normalize", category: 4, glyph: Glyph::Meter },
    ProToolSpec { id: "auto-duck-music", category: 4, glyph: Glyph::Waveform },
    ProToolSpec { id: "voice-boost", category: 4, glyph: Glyph::Volume },
    ProToolSpec { id: "music-bed", category: 4, glyph: Glyph::Music },
    ProToolSpec { id: "quick-fades", category: 4, glyph: Glyph::Sliders },
    ProToolSpec { id: "solo-track", category: 4, glyph: Glyph::VolumeOff },
    // ── Category 5: Titles, Color & Workflow ──
    ProToolSpec { id: "add-lower-third", category: 5, glyph: Glyph::TextMark },
    ProToolSpec { id: "add-viral-hook", category: 5, glyph: Glyph::TextMark },
    ProToolSpec { id: "cinematic-teal-orange", category: 5, glyph: Glyph::Filter },
    ProToolSpec { id: "copy-attributes", category: 5, glyph: Glyph::Copy },
    ProToolSpec { id: "paste-attributes", category: 5, glyph: Glyph::Sparkle },
    ProToolSpec { id: "strip-all-fx", category: 5, glyph: Glyph::Reset },
    ProToolSpec { id: "match-timeline-to-clip", category: 5, glyph: Glyph::Film },
    ProToolSpec { id: "clean-empty-tracks", category: 5, glyph: Glyph::Wand },
];

/// Localized `(title, description)` for each tool in [`PRO_TOOL_CATALOG`].
/// Spelled with literal `t("...")` calls so `scripts/locales.py` inventories every key.
fn pro_tool_copy(id: &str) -> (String, String) {
    match id {
        "split-all-tracks" => (t("proTools.splitAllTracks"), t("proTools.descSplitAllTracks")),
        "ripple-trim-head" => (t("proTools.rippleTrimHead"), t("proTools.descRippleTrimHead")),
        "ripple-trim-tail" => (t("proTools.rippleTrimTail"), t("proTools.descRippleTrimTail")),
        "ripple-delete" => (t("proTools.rippleDelete"), t("proTools.descRippleDelete")),
        "select-forward" => (t("proTools.selectTrackForward"), t("proTools.descSelectForward")),
        "select-backward" => (t("proTools.selectTrackBackward"), t("proTools.descSelectBackward")),
        "duplicate-append" => (t("proTools.duplicateAppend"), t("proTools.descDuplicateAppend")),
        "close-gaps" => (t("proTools.closeAllGaps"), t("proTools.descCloseGaps")),
        "marker-toggle" => (t("proTools.addRemoveMarker"), t("proTools.descMarkerToggle")),
        "marker-prev" => (t("proTools.prevMarker"), t("proTools.descMarkerPrev")),
        "marker-next" => (t("proTools.nextMarker"), t("proTools.descMarkerNext")),
        "marker-copy-chapters" => (t("proTools.copyYoutubeChapters"), t("proTools.descCopyChapters")),
        "marker-clear" => (t("proTools.clearMarkers"), t("proTools.descClearMarkers")),
        "loop-toggle" => (t("proTools.toggleLoop"), t("proTools.descLoopToggle")),
        "loop-in" => (t("proTools.setLoopIn"), t("proTools.descLoopIn")),
        "loop-out" => (t("proTools.setLoopOut"), t("proTools.descLoopOut")),
        "loop-clear" => (t("proTools.clearLoop"), t("proTools.descClearLoop")),
        "speed-half" => (t("proTools.speedHalf"), t("proTools.descSpeedHalf")),
        "speed-double" => (t("proTools.speedDouble"), t("proTools.descSpeedDouble")),
        "speed-quad" => (t("proTools.speedQuad"), t("proTools.descSpeedQuad")),
        "speed-ramp-hero" => (t("proTools.speedRampHero"), t("proTools.descSpeedRampHero")),
        "speed-ramp-burst" => (t("proTools.speedRampBurst"), t("proTools.descSpeedRampBurst")),
        "speed-reset" => (t("proTools.speedReset"), t("proTools.descSpeedReset")),
        "punch-in-zoom" => (t("proTools.punchInZoom"), t("proTools.descPunchInZoom")),
        "ken-burns-in" => (t("proTools.kenBurnsIn"), t("proTools.descKenBurnsIn")),
        "ken-burns-out" => (t("proTools.kenBurnsOut"), t("proTools.descKenBurnsOut")),
        "impact-shake-flash" => (t("proTools.impactShakeFlash"), t("proTools.descImpactShakeFlash")),
        "cinematic-letterbox" => (t("proTools.cinematicLetterbox"), t("proTools.descCinematicLetterbox")),
        "smart-vertical-reframe" => (t("proTools.smartVerticalReframe"), t("proTools.descSmartVerticalReframe")),
        "crossfade-all" => (t("proTools.crossfadeAllCuts"), t("proTools.descCrossfadeAll")),
        "guides-cycle" => (t("proTools.cycleGuides"), t("proTools.descCycleGuides")),
        "pip-tr" => (t("proTools.pipTopRight"), t("proTools.descPipTopRight")),
        "auto-cut-silence" => (t("proTools.autoCutSilence"), t("proTools.descAutoCutSilence")),
        "voice-enhancer" => (t("proTools.voiceEnhancer"), t("proTools.descVoiceEnhancer")),
        "auto-normalize" => (t("proTools.autoNormalize"), t("proTools.descAutoNormalize")),
        "auto-duck-music" => (t("proTools.autoDuckMusic"), t("proTools.descAutoDuckMusic")),
        "voice-boost" => (t("proTools.voiceBoost"), t("proTools.descVoiceBoost")),
        "music-bed" => (t("proTools.musicBed"), t("proTools.descMusicBed")),
        "quick-fades" => (t("proTools.quickFades"), t("proTools.descQuickFades")),
        "solo-track" => (t("proTools.soloTrack"), t("proTools.descSoloTrack")),
        "add-lower-third" => (t("proTools.addLowerThird"), t("proTools.descAddLowerThird")),
        "add-viral-hook" => (t("proTools.addViralHook"), t("proTools.descAddViralHook")),
        "cinematic-teal-orange" => (t("proTools.cinematicTealOrange"), t("proTools.descCinematicTealOrange")),
        "copy-attributes" => (t("proTools.copyAttributes"), t("proTools.descCopyAttributes")),
        "paste-attributes" => (t("proTools.pasteAttributes"), t("proTools.descPasteAttributes")),
        "strip-all-fx" => (t("proTools.stripAllFx"), t("proTools.descStripAllFx")),
        "match-timeline-to-clip" => (t("proTools.matchTimelineToClip"), t("proTools.descMatchTimelineToClip")),
        "clean-empty-tracks" => (t("proTools.cleanEmptyTracks"), t("proTools.descCleanEmptyTracks")),
        _ => (String::new(), String::new()),
    }
}

/// One timeline marker on the ruler, with a timestamp, label, and color index.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct TimelineMarker {
    pub time: f32,
    pub name: String,
    pub color: i32,
}

/// Per-timeline In / Out loop range in seconds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct LoopRange {
    pub in_point: Option<f32>,
    pub out_point: Option<f32>,
}

/// Sidecar project metadata stored in `<project_folder>/clipcut-tools.json`.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ProjectToolsMeta {
    /// Timeline markers keyed by `timeline_id`.
    pub markers: HashMap<String, Vec<TimelineMarker>>,
    /// In/Out loop ranges keyed by `timeline_id`.
    pub loop_ranges: HashMap<String, LoopRange>,
    /// Clip color tag (`1..=7`) keyed by `clip_id`.
    pub clip_tags: HashMap<String, i32>,
}

impl Studio {
    // ── persistence (`clipcut-tools.json`) ──

    pub(crate) fn load_tools_meta(&mut self) {
        self.tools_meta = self
            .session
            .as_ref()
            .map(|session| std::path::Path::new(session.path()).join(TOOLS_META_FILE))
            .and_then(|path| std::fs::read_to_string(path).ok())
            .and_then(|json| serde_json::from_str::<ProjectToolsMeta>(&json).ok())
            .unwrap_or_default();
    }

    pub(crate) fn save_tools_meta(&self) {
        let Some(session) = self.session.as_ref() else {
            return;
        };
        let path = std::path::Path::new(session.path()).join(TOOLS_META_FILE);
        if let Ok(json) = serde_json::to_string_pretty(&self.tools_meta) {
            let _ = std::fs::write(path, json);
        }
    }

    /// Color tag (`0` = default, `1..=7` = color palette) for `clip_id`.
    pub fn clip_tag_color(&self, clip_id: &str) -> i32 {
        self.tools_meta
            .clip_tags
            .get(clip_id)
            .copied()
            .unwrap_or(0)
            .clamp(0, 7)
    }

    /// Sorted markers for the active timeline.
    pub fn active_markers(&self) -> Vec<TimelineMarker> {
        let id = &self.timeline().id;
        let mut list = self
            .tools_meta
            .markers
            .get(id)
            .cloned()
            .unwrap_or_default();
        list.sort_by(|a, b| a.time.total_cmp(&b.time));
        list
    }

    /// Raw `(in_point, out_point)` for the active timeline (`-1.0` when unset).
    pub fn active_loop_points(&self) -> (f32, f32) {
        let id = &self.timeline().id;
        let range = self.tools_meta.loop_ranges.get(id).copied().unwrap_or_default();
        (
            range.in_point.unwrap_or(-1.0),
            range.out_point.unwrap_or(-1.0),
        )
    }

    /// Valid `(in_point, out_point)` when both are set and `out_point > in_point + 0.05`.
    pub fn active_loop_range(&self) -> Option<(f32, f32)> {
        let (in_pt, out_pt) = self.active_loop_points();
        if in_pt >= 0.0 && out_pt > in_pt + 0.05 {
            Some((in_pt, out_pt))
        } else {
            None
        }
    }

    /// Filtered rows for the `Ctrl+K` Quick Command Palette & Pro Tools Hub.
    pub fn pro_tool_rows(&self) -> Vec<crate::ui::ProToolRowData> {
        let q = self.pro_tools_query.trim().to_ascii_lowercase();
        let cat = self.pro_tools_category;
        PRO_TOOL_CATALOG
            .iter()
            .filter(|spec| cat == 0 || spec.category == cat)
            .filter_map(|spec| {
                let (title, desc) = pro_tool_copy(spec.id);
                let shortcut = crate::keymap::label(&self.prefs, spec.id);
                if !q.is_empty() {
                    let hay = format!(
                        "{} {} {} {}",
                        title.to_ascii_lowercase(),
                        desc.to_ascii_lowercase(),
                        spec.id,
                        shortcut.to_ascii_lowercase()
                    );
                    if !q.split_whitespace().all(|term| hay.contains(term)) {
                        return None;
                    }
                }
                Some(crate::ui::ProToolRowData {
                    id: spec.id.into(),
                    title: title.into(),
                    description: desc.into(),
                    category: spec.category,
                    shortcut: shortcut.into(),
                    glyph: spec.glyph,
                })
            })
            .collect()
    }

    pub fn open_pro_tools_palette(&mut self) {
        self.pro_tools_open = true;
        self.pro_tools_query.clear();
        self.pro_tools_category = 0;
    }

    pub fn close_pro_tools_palette(&mut self) {
        self.pro_tools_open = false;
    }

    /// Dispatches any of the 40+ Creator All-Rounder Pro Tools by action id.
    pub fn run_pro_tool(&mut self, action: &str) {
        log::info!("pro-tool: {action}");
        match action {
            "open-pro-tools" => self.open_pro_tools_palette(),

            // 1. Timeline Markers & YouTube Chapters
            "marker-toggle" => self.toggle_marker_at_playhead(),
            "marker-prev" => self.jump_marker(false),
            "marker-next" => self.jump_marker(true),
            "marker-copy-chapters" => self.copy_youtube_chapters(),
            "marker-clear" => self.clear_markers(),

            // 2. In / Out Loop Range & Loop Playback
            "loop-in" => self.set_loop_in(),
            "loop-out" => self.set_loop_out(),
            "loop-toggle" => self.toggle_loop_playback(),
            "loop-clear" => self.clear_loop_range(),

            // 3. Auto-Cut Silence (Smart Jump-Cut)
            "auto-cut-silence" => self.auto_cut_silence(),

            // 4. Copy & Paste Clip Attributes
            "copy-attributes" => self.copy_clip_attributes(),
            "paste-attributes" => self.paste_clip_attributes(),

            // 5. Ripple Close All Gaps
            "close-gaps" => self.close_all_gaps(),

            // 6. Track Select Forward
            "select-forward" => self.select_track_forward(),

            // 7. Quick Fades & Crossfade All Cuts
            "quick-fades" => self.apply_quick_fades(),
            "crossfade-all" => self.crossfade_all_cuts(),

            // 8. Clip Color Tags
            "tag-0" => self.set_selected_clips_tag(0),
            "tag-1" => self.set_selected_clips_tag(1),
            "tag-2" => self.set_selected_clips_tag(2),
            "tag-3" => self.set_selected_clips_tag(3),
            "tag-4" => self.set_selected_clips_tag(4),
            "tag-5" => self.set_selected_clips_tag(5),
            "tag-6" => self.set_selected_clips_tag(6),
            "tag-7" => self.set_selected_clips_tag(7),

            // 9. Preview Safe Zones, Rule-of-Thirds & 9:16 Crop Guides
            "guides-cycle" => {
                self.preview_guides = (self.preview_guides + 1) % 5;
            }
            "guides-0" => self.preview_guides = 0,
            "guides-1" => self.preview_guides = 1,
            "guides-2" => self.preview_guides = 2,
            "guides-3" => self.preview_guides = 3,
            "guides-4" => self.preview_guides = 4,

            // 10. Picture-in-Picture & Split-Screen Layouts
            "pip-reset" => self.apply_pip_layout(0),
            "pip-tl" => self.apply_pip_layout(1),
            "pip-tr" => self.apply_pip_layout(2),
            "pip-bl" => self.apply_pip_layout(3),
            "pip-br" => self.apply_pip_layout(4),
            "split-left" => self.apply_pip_layout(5),
            "split-right" => self.apply_pip_layout(6),
            "split-top" => self.apply_pip_layout(7),
            "split-bottom" => self.apply_pip_layout(8),

            // ── 30 New Creator Mega-Pack Pro Tools ──
            // Timeline & Cutting (11–16)
            "split-all-tracks" => self.split_all_tracks_at_playhead(),
            "ripple-trim-head" => self.ripple_trim_to_playhead(true),
            "ripple-trim-tail" => self.ripple_trim_to_playhead(false),
            "ripple-delete" => self.ripple_delete_pro(),
            "select-backward" => self.select_track_backward(),
            "duplicate-append" => self.duplicate_and_append(),

            // Speed & Rhythm (17–22)
            "speed-half" => self.apply_speed_preset(0.5),
            "speed-double" => self.apply_speed_preset(2.0),
            "speed-quad" => self.apply_speed_preset(4.0),
            "speed-ramp-hero" => self.apply_speed_ramp(true),
            "speed-ramp-burst" => self.apply_speed_ramp(false),
            "speed-reset" => self.reset_clip_speed(),

            // Visual, Motion & Framing (23–28)
            "punch-in-zoom" => self.toggle_punch_in_zoom(),
            "ken-burns-in" => self.apply_ken_burns(true),
            "ken-burns-out" => self.apply_ken_burns(false),
            "impact-shake-flash" => self.toggle_impact_shake_flash(),
            "cinematic-letterbox" => self.toggle_cinematic_letterbox(),
            "smart-vertical-reframe" => self.smart_vertical_reframe(),

            // Audio & Voice Polish (29–34)
            "voice-enhancer" => self.toggle_voice_enhancer_chain(),
            "auto-normalize" => self.auto_normalize_volume(),
            "auto-duck-music" => self.auto_duck_music_under_speech(),
            "voice-boost" => self.apply_voice_boost(),
            "music-bed" => self.apply_music_bed(),
            "solo-track" => self.toggle_solo_active_track(),

            // Titles, Color & Workflow (35–40)
            "add-lower-third" => self.add_styled_title_preset(false),
            "add-viral-hook" => self.add_styled_title_preset(true),
            "cinematic-teal-orange" => self.toggle_teal_orange_grade(),
            "strip-all-fx" => self.strip_all_effects_and_reset(),
            "match-timeline-to-clip" => self.match_timeline_to_clip(),
            "clean-empty-tracks" => self.clean_empty_tracks_and_tighten(),
            _ => {}
        }
    }

    // ── Tool 1: Timeline Markers & YouTube Chapters ──

    pub fn toggle_marker_at_playhead(&mut self) {
        let timeline_id = self.timeline().id.clone();
        let at = self.playhead.max(0.0);
        let tol = (1.5 / self.frame_rate().max(1.0)).max(0.05);
        let existing_pos = self
            .tools_meta
            .markers
            .get(&timeline_id)
            .and_then(|list| list.iter().position(|m| (m.time - at).abs() <= tol));
        if let Some(pos) = existing_pos {
            if let Some(entries) = self.tools_meta.markers.get_mut(&timeline_id) {
                entries.remove(pos);
            }
            self.save_tools_meta();
            self.notify(&t("proTools.markerRemoved"), false);
            return;
        }
        let next_num = self
            .tools_meta
            .markers
            .get(&timeline_id)
            .map_or(0, Vec::len)
            + 1;
        let default_name = self
            .timeline()
            .clips
            .iter()
            .filter(|clip| {
                clip.start <= f64::from(at) && f64::from(at) < clip.start + clip.duration
            })
            .max_by_key(|clip| -self.row_of(&clip.track_id))
            .map(|clip| clip.name.trim().to_owned())
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| format!("{} {next_num}", t("proTools.chapter")));
        let color = ((next_num - 1) % 7 + 1) as i32;
        let entries = self.tools_meta.markers.entry(timeline_id).or_default();
        entries.push(TimelineMarker {
            time: at,
            name: default_name.clone(),
            color,
        });
        entries.sort_by(|a, b| a.time.total_cmp(&b.time));
        self.save_tools_meta();
        self.notify(&tf("proTools.markerAdded", &[&default_name]), false);
    }

    pub fn jump_marker(&mut self, forward: bool) {
        let markers = self.active_markers();
        if markers.is_empty() {
            self.notify(&t("proTools.noMarkers"), false);
            return;
        }
        let here = self.playhead;
        let eps = 0.02;
        let target = if forward {
            markers
                .iter()
                .find(|m| m.time > here + eps)
                .or_else(|| markers.first())
        } else {
            markers
                .iter()
                .rev()
                .find(|m| m.time < here - eps)
                .or_else(|| markers.last())
        };
        if let Some(marker) = target {
            let time = marker.time;
            self.seek(time);
        }
    }

    pub fn clear_markers(&mut self) {
        let timeline_id = self.timeline().id.clone();
        if let Some(list) = self.tools_meta.markers.get_mut(&timeline_id) {
            list.clear();
        }
        self.save_tools_meta();
        self.notify(&t("proTools.markersCleared"), false);
    }

    pub fn copy_youtube_chapters(&mut self) {
        let markers = self.active_markers();
        if markers.is_empty() {
            self.notify(&t("proTools.noMarkers"), true);
            return;
        }
        let mut lines = Vec::new();
        if markers.first().is_none_or(|m| m.time > 0.5) {
            lines.push(format!("00:00 {}", t("proTools.intro")));
        }
        for (idx, marker) in markers.iter().enumerate() {
            let total = marker.time.max(0.0).floor() as u64;
            let h = total / 3600;
            let m = (total / 60) % 60;
            let s = total % 60;
            let stamp = if h > 0 {
                format!("{h}:{m:02}:{s:02}")
            } else {
                format!("{m:02}:{s:02}")
            };
            let title = if marker.name.trim().is_empty() {
                format!("{} {}", t("proTools.chapter"), idx + 1)
            } else {
                marker.name.trim().to_owned()
            };
            lines.push(format!("{stamp} {title}"));
        }
        let text = lines.join("\n");
        self.chapters_clipboard = text.clone();
        self.chapters_clipboard_token = self.chapters_clipboard_token.wrapping_add(1);
        if let Some(session) = self.session.as_ref() {
            let file = std::path::Path::new(session.path()).join("youtube-chapters.txt");
            let _ = std::fs::write(file, &text);
        }
        self.notify(&tf("proTools.chaptersCopied", &[&lines.len()]), false);
    }

    // ── Tool 2: In / Out Range & Loop Playback ──

    pub fn set_loop_in(&mut self) {
        let timeline_id = self.timeline().id.clone();
        let at = self.playhead.max(0.0);
        let duration = self.duration();
        let entry = self.tools_meta.loop_ranges.entry(timeline_id).or_default();
        entry.in_point = Some(at);
        if entry.out_point.is_none_or(|out| out <= at + 0.05) {
            entry.out_point = Some((at + 5.0).min(duration.max(at + 1.0)));
        }
        self.loop_playback = true;
        self.save_tools_meta();
        self.notify(&t("proTools.loopInSet"), false);
    }

    pub fn set_loop_out(&mut self) {
        let timeline_id = self.timeline().id.clone();
        let at = self.playhead.max(0.1);
        let entry = self.tools_meta.loop_ranges.entry(timeline_id).or_default();
        if entry.in_point.is_none_or(|in_pt| in_pt >= at - 0.05) {
            entry.in_point = Some(0.0);
        }
        entry.out_point = Some(at);
        self.loop_playback = true;
        self.save_tools_meta();
        self.notify(&t("proTools.loopOutSet"), false);
    }

    pub fn toggle_loop_playback(&mut self) {
        if !self.loop_playback && self.active_loop_range().is_none() {
            let timeline_id = self.timeline().id.clone();
            let (in_pt, out_pt) = if !self.selection.is_empty() {
                let mut min_s = f64::INFINITY;
                let mut max_e = 0.0_f64;
                for id in &self.selection {
                    if let Some(clip) = self.clip(id) {
                        min_s = min_s.min(clip.start);
                        max_e = max_e.max(clip.start + clip.duration);
                    }
                }
                if max_e > min_s + 0.05 {
                    (min_s as f32, max_e as f32)
                } else {
                    (0.0, self.duration().max(1.0))
                }
            } else {
                (0.0, self.duration().max(1.0))
            };
            self.tools_meta.loop_ranges.insert(
                timeline_id,
                LoopRange {
                    in_point: Some(in_pt),
                    out_point: Some(out_pt),
                },
            );
            self.save_tools_meta();
        }
        self.loop_playback = !self.loop_playback;
    }

    pub fn clear_loop_range(&mut self) {
        let timeline_id = self.timeline().id.clone();
        self.tools_meta.loop_ranges.remove(&timeline_id);
        self.loop_playback = false;
        self.save_tools_meta();
        self.notify(&t("proTools.loopCleared"), false);
    }

    // ── Tool 3: Auto-Cut Silence (Smart Jump-Cut) ──

    pub fn auto_cut_silence(&mut self) {
        let targets = self.target_clips_or_under_playhead();
        let mut clips: Vec<Clip> = targets
            .iter()
            .filter_map(|id| self.clip(id).cloned())
            .filter(|clip| {
                !self.locked(&clip.track_id)
                    && self.clip_has_sound(clip)
                    && clip.duration >= 0.6
            })
            .collect();
        if clips.is_empty() {
            self.notify(&t("proTools.selectAudioOrVideoClip"), true);
            return;
        }
        // Sort clips from right to left so ripple-trimming a later clip never
        // shifts an earlier clip's timeline position before its cuts run.
        clips.sort_by(|a, b| b.start.total_cmp(&a.start));

        const STEP: f64 = 0.025;
        const THRESHOLD: f32 = 0.022;
        const MIN_SILENCE: f64 = 0.35;
        const PAD: f64 = 0.06;
        let min_keep = f64::from(MIN_DURATION) * 3.0;

        let mut commands = Vec::new();
        let mut cuts_made = 0usize;

        for clip in &clips {
            let key = art_key(&clip.media_id, clip.audio_stream);
            let pyramid = self.peaks.get(&key).cloned().or_else(|| {
                let media_item = self.project().media_by_id(&clip.media_id)?;
                let project_path = self.session.as_ref().map(|s| s.path());
                concat_host::media::peaks(&media_item.path, clip.audio_stream, project_path)
                    .ok()
                    .map(|p| Arc::new(Pyramid::of(p)))
            });
            let Some(peaks) = pyramid else {
                continue;
            };
            if peaks.finest().is_empty() {
                continue;
            }
            let speed = clip.speed.max(0.0625);
            let level = peaks.level_for((STEP * speed) as f32);
            let steps = ((clip.duration / STEP).floor() as usize).max(1);
            let mut silent_spans: Vec<(f64, f64)> = Vec::new();
            let mut run_start: Option<f64> = None;

            for i in 0..steps {
                let t0 = i as f64 * STEP;
                let t1 = ((i + 1) as f64 * STEP).min(clip.duration);
                let src0 = (clip.source_start + t0 * speed) as f32;
                let src1 = (clip.source_start + t1 * speed) as f32;
                let (low, high) = level.extremes(src0, src1);
                let amp = high.max(-low);
                if amp < THRESHOLD {
                    if run_start.is_none() {
                        run_start = Some(t0);
                    }
                } else if let Some(s0) = run_start.take() {
                    if t0 - s0 >= MIN_SILENCE {
                        let padded_start = if s0 <= STEP { 0.0 } else { s0 + PAD };
                        let padded_end = (t0 - PAD).max(padded_start);
                        if padded_end - padded_start >= MIN_SILENCE * 0.5 {
                            silent_spans.push((clip.start + padded_start, clip.start + padded_end));
                        }
                    }
                }
            }
            if let Some(s0) = run_start.take() {
                let t0 = clip.duration;
                if t0 - s0 >= MIN_SILENCE {
                    let padded_start = if s0 <= STEP { 0.0 } else { s0 + PAD };
                    let padded_end = t0;
                    if padded_end - padded_start >= MIN_SILENCE * 0.5 {
                        silent_spans.push((clip.start + padded_start, clip.start + padded_end));
                    }
                }
            }

            if silent_spans.is_empty() {
                continue;
            }

            // Process silent intervals from right to left on `clip.id`.
            // Because `SplitClips` keeps `clip.id` on the head (left) piece,
            // splitting at `s_end` and ripple-trimming the tail of `clip.id`
            // by `-(s_end - s_start)` removes each silent pause and ripples
            // all later pieces left without needing minted tail IDs.
            let mut current_end = clip.start + clip.duration;
            for &(s_start, s_end) in silent_spans.iter().rev() {
                let s_end = s_end.min(current_end);
                let s_start = s_start.max(clip.start);
                if s_end - s_start < min_keep {
                    continue;
                }
                let touches_head = s_start <= clip.start + min_keep;
                let touches_tail = s_end >= current_end - min_keep;

                if touches_head && touches_tail {
                    // Whole remaining piece is silent; leave at least a tiny sliver or skip
                    continue;
                } else if touches_tail {
                    let cut_len = current_end - s_start;
                    if current_end - clip.start - cut_len >= min_keep {
                        commands.push(Command::TrimClip {
                            clip_id: clip.id.clone(),
                            edge: TrimEdge::End,
                            delta: -cut_len,
                            ripple: true,
                        });
                        current_end = s_start;
                        cuts_made += 1;
                    }
                } else if touches_head {
                    let cut_len = s_end - clip.start;
                    if current_end - clip.start - cut_len >= min_keep {
                        commands.push(Command::TrimClip {
                            clip_id: clip.id.clone(),
                            edge: TrimEdge::Start,
                            delta: cut_len,
                            ripple: true,
                        });
                        cuts_made += 1;
                    }
                } else {
                    // Interior silent pause: split at s_end, then ripple-trim tail back to s_start.
                    commands.push(Command::SplitClips {
                        clip_ids: vec![clip.id.clone()],
                        time: s_end,
                    });
                    commands.push(Command::TrimClip {
                        clip_id: clip.id.clone(),
                        edge: TrimEdge::End,
                        delta: -(s_end - s_start),
                        ripple: true,
                    });
                    current_end = s_start;
                    cuts_made += 1;
                }
            }
        }

        if commands.is_empty() {
            self.notify(&t("proTools.noSilenceFound"), false);
            return;
        }
        self.flush_commit();
        self.apply(Command::Batch { commands });
        self.notify(&tf("proTools.silenceCutCount", &[&cuts_made]), false);
    }

    // ── Tool 4: Copy & Paste Clip Attributes ──

    pub fn copy_clip_attributes(&mut self) {
        let target = self
            .menu_target
            .clone()
            .or_else(|| self.sole_selection())
            .or_else(|| self.selection.first().cloned());
        let Some(clip) = target.and_then(|id| self.clip(&id).cloned()) else {
            self.notify(&t("proTools.selectClipFirst"), true);
            return;
        };
        let name = clip.name.clone();
        self.copied_attributes = Some(clip);
        self.notify(&tf("proTools.attributesCopied", &[&name]), false);
    }

    pub fn paste_clip_attributes(&mut self) {
        let Some(source) = self.copied_attributes.clone() else {
            self.notify(&t("proTools.noAttributesCopied"), true);
            return;
        };
        let targets = self.target_clips_or_under_playhead();
        if targets.is_empty() {
            self.notify(&t("proTools.selectClipFirst"), true);
            return;
        }
        let mut commands = Vec::new();
        let mut count = 0usize;
        for id in &targets {
            let Some(clip) = self.clip(id) else {
                continue;
            };
            if self.locked(&clip.track_id) {
                continue;
            }
            commands.push(Command::SetClipTransform {
                clip_id: id.clone(),
                scale: Some(source.scale),
                offset_x: Some(source.offset_x),
                offset_y: Some(source.offset_y),
                rotation: Some(source.rotation),
                stretch_x: Some(source.stretch_x),
                stretch_y: Some(source.stretch_y),
            });
            if (clip.speed - source.speed).abs() > 1e-4 {
                commands.push(Command::SetClipSpeed {
                    clip_id: id.clone(),
                    speed: source.speed,
                    ripple: false,
                });
            }
            commands.push(Command::UpdateClip {
                clip_id: id.clone(),
                patch: ClipPatch {
                    volume: Some(source.volume),
                    fade_in: Some(source.fade_in.min(clip.duration * 0.5)),
                    fade_out: Some(source.fade_out.min(clip.duration * 0.5)),
                    opacity: Some(source.opacity),
                    flip_h: Some(source.flip_h),
                    flip_v: Some(source.flip_v),
                    blend: Some(source.blend.clone()),
                    crop: Some(source.crop),
                    motion: Some(source.motion.clone()),
                    video_effects: Some(source.video_effects.clone()),
                    filters: Some(source.filters.clone()),
                    ..ClipPatch::default()
                },
            });
            count += 1;
        }
        if commands.is_empty() {
            return;
        }
        self.flush_commit();
        self.apply(Command::Batch { commands });
        self.notify(&tf("proTools.attributesPasted", &[&count]), false);
    }

    // ── Tool 5: Ripple Close All Gaps ──

    pub fn close_all_gaps(&mut self) {
        let timeline = self.timeline();
        let mut moves = Vec::new();
        for track in &timeline.tracks {
            if self.locked(&track.id) {
                continue;
            }
            let mut track_clips: Vec<&Clip> = timeline
                .clips
                .iter()
                .filter(|c| c.track_id == track.id)
                .map(AsRef::as_ref)
                .collect();
            track_clips.sort_by(|a, b| a.start.total_cmp(&b.start));
            let mut cursor = 0.0_f64;
            for clip in track_clips {
                if clip.start > cursor + 1e-3 {
                    moves.push(ClipMove {
                        clip_id: clip.id.clone(),
                        track_id: track.id.clone(),
                        start: cursor,
                    });
                }
                cursor += clip.duration;
            }
        }
        if moves.is_empty() {
            self.notify(&t("proTools.noGapsToClose"), false);
            return;
        }
        let count = moves.len();
        self.flush_commit();
        self.apply(Command::MoveClips { moves });
        self.notify(&tf("proTools.closedGapsCount", &[&count]), false);
    }

    // ── Tool 6: Track Select Forward (`A`) ──

    pub fn select_track_forward(&mut self) {
        self.flush_commit();
        let anchor = self
            .menu_target
            .as_deref()
            .and_then(|id| self.clip(id))
            .map(|clip| clip.start)
            .unwrap_or_else(|| f64::from(self.playhead))
            - 1e-3;
        let selected: Vec<String> = self
            .timeline()
            .clips
            .iter()
            .filter(|clip| !self.locked(&clip.track_id) && clip.start + clip.duration > anchor && clip.start >= anchor)
            .map(|clip| clip.id.clone())
            .collect();
        let count = selected.len();
        self.selection = selected;
        self.transition_selected = None;
        self.notify(&tf("proTools.selectedForwardCount", &[&count]), false);
    }

    // ── Tool 7: Quick Fades & Crossfade All Cuts ──

    pub fn apply_quick_fades(&mut self) {
        let targets = self.target_clips_or_under_playhead();
        let clips: Vec<Clip> = targets
            .iter()
            .filter_map(|id| self.clip(id).cloned())
            .filter(|clip| !self.locked(&clip.track_id))
            .collect();
        if clips.is_empty() {
            self.notify(&t("proTools.selectClipFirst"), true);
            return;
        }
        let all_have_fades = clips
            .iter()
            .all(|clip| clip.fade_in > 0.05 && clip.fade_out > 0.05);
        let commands: Vec<Command> = clips
            .iter()
            .map(|clip| {
                let dur = if all_have_fades {
                    0.0
                } else {
                    0.5_f64.min(clip.duration * 0.4)
                };
                Command::UpdateClip {
                    clip_id: clip.id.clone(),
                    patch: ClipPatch {
                        fade_in: Some(dur),
                        fade_out: Some(dur),
                        ..ClipPatch::default()
                    },
                }
            })
            .collect();
        let count = commands.len();
        self.flush_commit();
        self.apply(Command::Batch { commands });
        if all_have_fades {
            self.notify(&t("proTools.quickFadesCleared"), false);
        } else {
            self.notify(&tf("proTools.quickFadesApplied", &[&count]), false);
        }
    }

    pub fn crossfade_all_cuts(&mut self) {
        let transition_id = Catalogue::builtin()
            .of_kind(PackageKind::Transition)
            .find(|pkg| {
                let id = pkg.id();
                id.contains("dissolve") || id.contains("crossfade") || id.contains("fade")
            })
            .or_else(|| Catalogue::builtin().of_kind(PackageKind::Transition).next())
            .map(|pkg| pkg.id().to_owned())
            .unwrap_or_else(|| "concat.crossfade".to_owned());

        let selected_tracks: HashSet<String> = self
            .selection
            .iter()
            .filter_map(|id| self.clip(id).map(|c| c.track_id.clone()))
            .collect();

        let incoming_clips: Vec<Arc<Clip>> = self
            .timeline()
            .clips
            .iter()
            .filter(|clip| {
                !self.locked(&clip.track_id)
                    && clip.kind.is_visual()
                    && (selected_tracks.is_empty() || selected_tracks.contains(&clip.track_id))
                    && self.transition_duration(clip, 0.5).is_some()
            })
            .cloned()
            .collect();

        if incoming_clips.is_empty() {
            self.notify(&t("proTools.noAdjacentCuts"), true);
            return;
        }

        let all_have_transition = incoming_clips.iter().all(|c| c.transition_in.is_some());
        let commands: Vec<Command> = incoming_clips
            .iter()
            .filter_map(|clip| {
                let next_transition = if all_have_transition {
                    None
                } else {
                    let duration = self.transition_duration(clip, 0.5)?;
                    Some(Transition {
                        id: transition_id.clone(),
                        duration,
                        params: BTreeMap::new(),
                    })
                };
                Some(Command::UpdateClip {
                    clip_id: clip.id.clone(),
                    patch: ClipPatch {
                        transition_in: Some(next_transition),
                        ..ClipPatch::default()
                    },
                })
            })
            .collect();
        let count = commands.len();
        self.flush_commit();
        self.apply(Command::Batch { commands });
        self.notify(&tf("proTools.crossfadesApplied", &[&count]), false);
    }

    // ── Tool 8: Clip Color Tags ──

    pub fn set_selected_clips_tag(&mut self, color_index: i32) {
        let color_index = color_index.clamp(0, 7);
        let targets = self.target_clips_or_under_playhead();
        if targets.is_empty() {
            self.notify(&t("proTools.selectClipFirst"), true);
            return;
        }
        for id in &targets {
            if color_index == 0 {
                self.tools_meta.clip_tags.remove(id);
            } else {
                self.tools_meta.clip_tags.insert(id.clone(), color_index);
            }
        }
        self.save_tools_meta();
    }

    // ── Tool 10: Picture-in-Picture & Split-Screen Layouts ──

    pub fn apply_pip_layout(&mut self, preset: i32) {
        let targets = self.target_clips_or_under_playhead();
        let clips: Vec<Clip> = targets
            .iter()
            .filter_map(|id| self.clip(id).cloned())
            .filter(|clip| !self.locked(&clip.track_id) && clip.kind.is_visual())
            .collect();
        if clips.is_empty() {
            self.notify(&t("proTools.selectVisualClipFirst"), true);
            return;
        }

        let (scale, offset_x, offset_y, crop) = match preset {
            // 0: Reset Full Frame
            0 => (1.0, 0.0, 0.0, None),
            // 1: Top-Left PiP (32% scale, inset margin)
            1 => (0.32, -0.31, -0.31, None),
            // 2: Top-Right PiP
            2 => (0.32, 0.31, -0.31, None),
            // 3: Bottom-Left PiP
            3 => (0.32, -0.31, 0.31, None),
            // 4: Bottom-Right PiP
            4 => (0.32, 0.31, 0.31, None),
            // 5: Left 50/50 Split-Screen
            5 => (
                1.0,
                -0.25,
                0.0,
                Some(model::Crop {
                    left: 0.25,
                    right: 0.25,
                    top: 0.0,
                    bottom: 0.0,
                }),
            ),
            // 6: Right 50/50 Split-Screen
            6 => (
                1.0,
                0.25,
                0.0,
                Some(model::Crop {
                    left: 0.25,
                    right: 0.25,
                    top: 0.0,
                    bottom: 0.0,
                }),
            ),
            // 7: Top 50/50 Split-Screen
            7 => (
                1.0,
                0.0,
                -0.25,
                Some(model::Crop {
                    left: 0.0,
                    right: 0.0,
                    top: 0.25,
                    bottom: 0.25,
                }),
            ),
            // 8: Bottom 50/50 Split-Screen
            _ => (
                1.0,
                0.0,
                0.25,
                Some(model::Crop {
                    left: 0.0,
                    right: 0.0,
                    top: 0.25,
                    bottom: 0.25,
                }),
            ),
        };

        let mut commands = Vec::new();
        for clip in &clips {
            commands.push(Command::SetClipTransform {
                clip_id: clip.id.clone(),
                scale: Some(scale),
                offset_x: Some(offset_x),
                offset_y: Some(offset_y),
                rotation: Some(0.0),
                stretch_x: Some(1.0),
                stretch_y: Some(1.0),
            });
            commands.push(Command::UpdateClip {
                clip_id: clip.id.clone(),
                patch: ClipPatch {
                    crop: Some(crop),
                    ..ClipPatch::default()
                },
            });
        }
        self.flush_commit();
        self.apply(Command::Batch { commands });
        self.notify(&t("proTools.layoutApplied"), false);
    }

    // ═══════════════════════════════════════════════════════════════════════
    // 30 NEW CREATOR MEGA-PACK PRO TOOLS
    // ═══════════════════════════════════════════════════════════════════════

    // ── Timeline & Cutting (11–16) ──

    pub fn split_all_tracks_at_playhead(&mut self) {
        let at = f64::from(self.playhead);
        let min_keep = f64::from(MIN_DURATION) * 2.0;
        let clip_ids: Vec<String> = self
            .timeline()
            .clips
            .iter()
            .filter(|clip| {
                !self.locked(&clip.track_id)
                    && clip.start + min_keep < at
                    && at < clip.start + clip.duration - min_keep
            })
            .map(|clip| clip.id.clone())
            .collect();
        if clip_ids.is_empty() {
            self.notify(&t("proTools.noClipAtPlayhead"), true);
            return;
        }
        let count = clip_ids.len();
        self.flush_commit();
        self.apply(Command::SplitClips { clip_ids, time: at });
        self.notify(&tf("proTools.splitAllCount", &[&count]), false);
    }

    pub fn ripple_trim_to_playhead(&mut self, head: bool) {
        let at = f64::from(self.playhead);
        let min_keep = f64::from(MIN_DURATION) * 2.0;
        let selected_set: HashSet<&str> = self.selection.iter().map(String::as_str).collect();
        let all_spanning: Vec<Clip> = self
            .timeline()
            .clips
            .iter()
            .filter(|clip| {
                !self.locked(&clip.track_id)
                    && clip.start + min_keep < at
                    && at < clip.start + clip.duration - min_keep
            })
            .map(|c| (**c).clone())
            .collect();
        let targets: Vec<Clip> = if !selected_set.is_empty() {
            let sel: Vec<Clip> = all_spanning
                .iter()
                .filter(|c| selected_set.contains(c.id.as_str()))
                .cloned()
                .collect();
            if sel.is_empty() { all_spanning } else { sel }
        } else {
            all_spanning
        };
        if targets.is_empty() {
            self.notify(&t("proTools.noClipAtPlayhead"), true);
            return;
        }
        let mut commands = Vec::new();
        let mut new_playhead: Option<f32> = None;
        for clip in &targets {
            if head {
                let delta = at - clip.start;
                if clip.duration - delta >= min_keep {
                    commands.push(Command::TrimClip {
                        clip_id: clip.id.clone(),
                        edge: TrimEdge::Start,
                        delta,
                        ripple: true,
                    });
                    new_playhead = Some(new_playhead.map_or(clip.start as f32, |p| p.min(clip.start as f32)));
                }
            } else {
                let tail = clip.start + clip.duration;
                let delta = -(tail - at);
                if clip.duration + delta >= min_keep {
                    commands.push(Command::TrimClip {
                        clip_id: clip.id.clone(),
                        edge: TrimEdge::End,
                        delta,
                        ripple: true,
                    });
                }
            }
        }
        if commands.is_empty() {
            self.notify(&t("proTools.noClipAtPlayhead"), true);
            return;
        }
        let count = commands.len();
        self.flush_commit();
        self.apply(Command::Batch { commands });
        if let Some(pos) = new_playhead {
            self.seek(pos);
        }
        let msg = if head {
            tf("proTools.rippleTrimHeadDone", &[&count])
        } else {
            tf("proTools.rippleTrimTailDone", &[&count])
        };
        self.notify(&msg, false);
    }

    pub fn ripple_delete_pro(&mut self) {
        let targets = self.target_clips_or_under_playhead();
        let clip_ids: Vec<String> = targets
            .into_iter()
            .filter(|id| self.clip(id).is_some_and(|c| !self.locked(&c.track_id)))
            .collect();
        if clip_ids.is_empty() {
            self.notify(&t("proTools.selectClipFirst"), true);
            return;
        }
        let count = clip_ids.len();
        self.flush_commit();
        self.apply(Command::RemoveClips {
            clip_ids,
            ripple: true,
        });
        self.selection.clear();
        self.transition_selected = None;
        self.notify(&tf("proTools.rippleDeleteCount", &[&count]), false);
    }

    pub fn select_track_backward(&mut self) {
        self.flush_commit();
        let anchor = self
            .menu_target
            .as_deref()
            .and_then(|id| self.clip(id))
            .map(|clip| clip.start + clip.duration)
            .unwrap_or_else(|| f64::from(self.playhead))
            + 1e-3;
        let selected: Vec<String> = self
            .timeline()
            .clips
            .iter()
            .filter(|clip| !self.locked(&clip.track_id) && clip.start <= anchor)
            .map(|clip| clip.id.clone())
            .collect();
        let count = selected.len();
        self.selection = selected;
        self.transition_selected = None;
        self.notify(&tf("proTools.selectedBackwardCount", &[&count]), false);
    }

    pub fn duplicate_and_append(&mut self) {
        let targets = self.target_clips_or_under_playhead();
        let clips: Vec<Clip> = targets
            .iter()
            .filter_map(|id| self.clip(id).cloned())
            .filter(|c| !self.locked(&c.track_id))
            .collect();
        if clips.is_empty() {
            self.notify(&t("proTools.selectClipFirst"), true);
            return;
        }
        // Compute per-track insertion span so following clips on the same track
        // ripple forward cleanly and duplicates land right after the selection.
        let mut track_spans: HashMap<String, (f64, f64)> = HashMap::new();
        for c in &clips {
            let entry = track_spans
                .entry(c.track_id.clone())
                .or_insert((c.start, c.start + c.duration));
            entry.0 = entry.0.min(c.start);
            entry.1 = entry.1.max(c.start + c.duration);
        }
        let selected_ids: HashSet<String> = clips.iter().map(|c| c.id.clone()).collect();
        let mut moves = Vec::new();
        for c in &self.timeline().clips {
            if selected_ids.contains(&c.id) || self.locked(&c.track_id) {
                continue;
            }
            if let Some(&(s0, s1)) = track_spans.get(&c.track_id) {
                let shift = (s1 - s0).max(0.0);
                if c.start >= s1 - 1e-3 && shift > 1e-4 {
                    moves.push(ClipMove {
                        clip_id: c.id.clone(),
                        track_id: c.track_id.clone(),
                        start: c.start + shift,
                    });
                }
            }
        }
        let mut commands = Vec::new();
        if !moves.is_empty() {
            commands.push(Command::MoveClips { moves });
        }
        let clip_ids: Vec<String> = clips.iter().map(|c| c.id.clone()).collect();
        let count = clip_ids.len();
        commands.push(Command::DuplicateClips { clip_ids });
        self.flush_commit();
        self.apply(Command::Batch { commands });
        self.notify(&tf("proTools.duplicatedAppendCount", &[&count]), false);
    }

    // ── Speed & Rhythm (17–22) ──

    pub fn apply_speed_preset(&mut self, speed: f64) {
        let targets = self.target_clips_or_under_playhead();
        let clips: Vec<Clip> = targets
            .iter()
            .filter_map(|id| self.clip(id).cloned())
            .filter(|c| !self.locked(&c.track_id))
            .collect();
        if clips.is_empty() {
            self.notify(&t("proTools.selectClipFirst"), true);
            return;
        }
        let mut commands = Vec::new();
        for clip in &clips {
            commands.push(Command::SetClipSpeed {
                clip_id: clip.id.clone(),
                speed,
                ripple: true,
            });
            commands.push(Command::UpdateClip {
                clip_id: clip.id.clone(),
                patch: ClipPatch {
                    preserve_pitch: Some(true),
                    ..ClipPatch::default()
                },
            });
        }
        let count = clips.len();
        self.flush_commit();
        self.apply(Command::Batch { commands });
        let label = format!("{speed:.1}x");
        self.notify(&tf("proTools.speedApplied", &[&label, &count]), false);
    }

    pub fn apply_speed_ramp(&mut self, hero_slow_mo: bool) {
        let targets = self.target_clips_or_under_playhead();
        let clips: Vec<Clip> = targets
            .iter()
            .filter_map(|id| self.clip(id).cloned())
            .filter(|c| !self.locked(&c.track_id))
            .collect();
        if clips.is_empty() {
            self.notify(&t("proTools.selectClipFirst"), true);
            return;
        }
        let curve = if hero_slow_mo {
            vec![
                SpeedPoint { at: 0.0, speed: 2.0, slope: Some(0.0) },
                SpeedPoint { at: 0.22, speed: 0.4, slope: Some(0.0) },
                SpeedPoint { at: 0.78, speed: 0.4, slope: Some(0.0) },
                SpeedPoint { at: 1.0, speed: 2.0, slope: Some(0.0) },
            ]
        } else {
            vec![
                SpeedPoint { at: 0.0, speed: 1.0, slope: Some(0.0) },
                SpeedPoint { at: 0.25, speed: 3.0, slope: Some(0.0) },
                SpeedPoint { at: 0.75, speed: 3.0, slope: Some(0.0) },
                SpeedPoint { at: 1.0, speed: 1.0, slope: Some(0.0) },
            ]
        };
        let commands: Vec<Command> = clips
            .iter()
            .map(|clip| Command::SetClipSpeedCurve {
                clip_id: clip.id.clone(),
                curve: Some(curve.clone()),
                ripple: true,
            })
            .collect();
        let count = commands.len();
        self.flush_commit();
        self.apply(Command::Batch { commands });
        self.notify(&tf("proTools.speedRampApplied", &[&count]), false);
    }

    pub fn reset_clip_speed(&mut self) {
        let targets = self.target_clips_or_under_playhead();
        let clips: Vec<Clip> = targets
            .iter()
            .filter_map(|id| self.clip(id).cloned())
            .filter(|c| !self.locked(&c.track_id))
            .collect();
        if clips.is_empty() {
            self.notify(&t("proTools.selectClipFirst"), true);
            return;
        }
        let mut commands = Vec::new();
        for clip in &clips {
            if clip.speed_curve.is_some() {
                commands.push(Command::SetClipSpeedCurve {
                    clip_id: clip.id.clone(),
                    curve: None,
                    ripple: false,
                });
            }
            commands.push(Command::SetClipSpeed {
                clip_id: clip.id.clone(),
                speed: 1.0,
                ripple: true,
            });
        }
        let count = clips.len();
        self.flush_commit();
        self.apply(Command::Batch { commands });
        self.notify(&tf("proTools.speedResetCount", &[&count]), false);
    }

    // ── Visual, Motion & Framing (23–28) ──

    pub fn toggle_punch_in_zoom(&mut self) {
        let targets = self.target_clips_or_under_playhead();
        let clips: Vec<Clip> = targets
            .iter()
            .filter_map(|id| self.clip(id).cloned())
            .filter(|c| !self.locked(&c.track_id) && c.kind.is_visual())
            .collect();
        if clips.is_empty() {
            self.notify(&t("proTools.selectVisualClipFirst"), true);
            return;
        }
        let all_punched = clips.iter().all(|c| (c.scale - 1.15).abs() < 0.03);
        let next_scale = if all_punched { 1.0 } else { 1.15 };
        let commands: Vec<Command> = clips
            .iter()
            .map(|clip| Command::SetClipTransform {
                clip_id: clip.id.clone(),
                scale: Some(next_scale),
                offset_x: None,
                offset_y: None,
                rotation: None,
                stretch_x: None,
                stretch_y: None,
            })
            .collect();
        self.flush_commit();
        self.apply(Command::Batch { commands });
        let msg = if all_punched {
            t("proTools.punchInReset")
        } else {
            t("proTools.punchInApplied")
        };
        self.notify(&msg, false);
    }

    pub fn apply_ken_burns(&mut self, zoom_in: bool) {
        let targets = self.target_clips_or_under_playhead();
        let clips: Vec<Clip> = targets
            .iter()
            .filter_map(|id| self.clip(id).cloned())
            .filter(|c| !self.locked(&c.track_id) && c.kind.is_visual())
            .collect();
        if clips.is_empty() {
            self.notify(&t("proTools.selectVisualClipFirst"), true);
            return;
        }
        let (from_s, to_s) = if zoom_in { (1.0, 1.15) } else { (1.18, 1.0) };
        let mut commands = Vec::new();
        for clip in &clips {
            commands.push(Command::ClearClipKeys {
                clip_id: clip.id.clone(),
                property: KeyProperty::Scale,
            });
            commands.push(Command::SetClipKey {
                clip_id: clip.id.clone(),
                property: KeyProperty::Scale,
                at: 0.0,
                value: from_s,
                ease: KeyEase::IN_OUT,
            });
            commands.push(Command::SetClipKey {
                clip_id: clip.id.clone(),
                property: KeyProperty::Scale,
                at: 1.0,
                value: to_s,
                ease: KeyEase::IN_OUT,
            });
        }
        let count = clips.len();
        self.flush_commit();
        self.apply(Command::Batch { commands });
        self.notify(&tf("proTools.kenBurnsApplied", &[&count]), false);
    }

    pub fn toggle_impact_shake_flash(&mut self) {
        self.toggle_visual_effect_pack(
            &["concat.shake", "concat.light-leak-flash"],
            t("proTools.impactApplied"),
            t("proTools.impactRemoved"),
        );
    }

    pub fn toggle_cinematic_letterbox(&mut self) {
        let targets = self.target_clips_or_under_playhead();
        let clips: Vec<Clip> = targets
            .iter()
            .filter_map(|id| self.clip(id).cloned())
            .filter(|c| !self.locked(&c.track_id) && c.kind.is_visual())
            .collect();
        if clips.is_empty() {
            self.notify(&t("proTools.selectVisualClipFirst"), true);
            return;
        }
        let all_cropped = clips.iter().all(|c| {
            c.crop
                .is_some_and(|cr| cr.top >= 0.10 && cr.bottom >= 0.10)
        });
        let next_crop = if all_cropped {
            None
        } else {
            Some(model::Crop {
                left: 0.0,
                right: 0.0,
                top: 0.125,
                bottom: 0.125,
            })
        };
        let commands: Vec<Command> = clips
            .iter()
            .map(|clip| Command::UpdateClip {
                clip_id: clip.id.clone(),
                patch: ClipPatch {
                    crop: Some(next_crop),
                    ..ClipPatch::default()
                },
            })
            .collect();
        self.flush_commit();
        self.apply(Command::Batch { commands });
        let msg = if all_cropped {
            t("proTools.letterboxRemoved")
        } else {
            t("proTools.letterboxApplied")
        };
        self.notify(&msg, false);
    }

    pub fn smart_vertical_reframe(&mut self) {
        let timeline = self.timeline();
        let timeline_id = timeline.id.clone();
        let mut video = timeline.video.clone();
        let mut commands = Vec::new();
        if video.width >= video.height {
            video.width = 1080;
            video.height = 1920;
            commands.push(Command::SetTimelineVideo {
                timeline_id,
                video,
            });
        }
        let selected_visual: Vec<String> = self
            .selection
            .iter()
            .filter(|id| {
                self.clip(id)
                    .is_some_and(|c| !self.locked(&c.track_id) && c.kind.is_visual())
            })
            .cloned()
            .collect();
        let visual_ids: Vec<String> = if !selected_visual.is_empty() {
            selected_visual
        } else {
            self.timeline()
                .clips
                .iter()
                .filter(|c| !self.locked(&c.track_id) && c.kind.is_visual())
                .map(|c| c.id.clone())
                .collect()
        };
        for clip_id in &visual_ids {
            commands.push(Command::FrameClip {
                clip_id: clip_id.clone(),
                framing: Framing::Fill,
                at: 0.0,
            });
        }
        if commands.is_empty() {
            self.notify(&t("proTools.selectVisualClipFirst"), true);
            return;
        }
        self.flush_commit();
        self.apply(Command::Batch { commands });
        self.notify(&t("proTools.verticalReframeDone"), false);
    }

    // ── Audio & Voice Polish (29–34) ──

    pub fn toggle_voice_enhancer_chain(&mut self) {
        let targets = self.target_clips_or_under_playhead();
        let clips: Vec<Clip> = targets
            .iter()
            .filter_map(|id| self.clip(id).cloned())
            .filter(|c| !self.locked(&c.track_id) && self.clip_has_sound(c))
            .collect();
        if clips.is_empty() {
            self.notify(&t("proTools.selectAudioOrVideoClip"), true);
            return;
        }
        let chain_ids = ["concat.denoise", "concat.enhance-voice", "concat.loudness"];
        let all_present = clips.iter().all(|c| {
            chain_ids
                .iter()
                .all(|id| c.filters.iter().any(|f| f.id == *id))
        });
        let commands: Vec<Command> = clips
            .iter()
            .map(|clip| {
                let mut filters = clip.filters.clone();
                if all_present {
                    filters.retain(|f| !chain_ids.contains(&f.id.as_str()));
                } else {
                    for id in &chain_ids {
                        if !filters.iter().any(|f| f.id == *id) {
                            filters.push(AppliedFilter::new((*id).to_owned()));
                        }
                    }
                }
                Command::UpdateClip {
                    clip_id: clip.id.clone(),
                    patch: ClipPatch {
                        filters: Some(filters),
                        ..ClipPatch::default()
                    },
                }
            })
            .collect();
        self.flush_commit();
        self.apply(Command::Batch { commands });
        let msg = if all_present {
            t("proTools.voiceEnhancerRemoved")
        } else {
            t("proTools.voiceEnhancerApplied")
        };
        self.notify(&msg, false);
    }

    pub fn auto_normalize_volume(&mut self) {
        let targets = self.target_clips_or_under_playhead();
        let clips: Vec<Clip> = targets
            .iter()
            .filter_map(|id| self.clip(id).cloned())
            .filter(|c| !self.locked(&c.track_id) && self.clip_has_sound(c))
            .collect();
        if clips.is_empty() {
            self.notify(&t("proTools.selectAudioOrVideoClip"), true);
            return;
        }
        let mut commands = Vec::new();
        for clip in &clips {
            let Some(peaks) = self.load_peaks_for_clip(clip) else {
                continue;
            };
            if peaks.finest().is_empty() {
                continue;
            }
            let speed = clip.speed.max(0.0625);
            let src0 = clip.source_start as f32;
            let src1 = (clip.source_start + clip.duration * speed) as f32;
            let level = peaks.level_for(0.02);
            let (low, high) = level.extremes(src0, src1);
            let peak = high.max(-low);
            if peak < 1e-4 {
                continue;
            }
            // Target -1 dB (0.891) without exceeding 4x (+12 dB) amplification.
            let target_vol = (0.891_f64 / f64::from(peak)).clamp(0.15, 4.0);
            commands.push(Command::UpdateClip {
                clip_id: clip.id.clone(),
                patch: ClipPatch {
                    volume: Some(target_vol),
                    ..ClipPatch::default()
                },
            });
        }
        if commands.is_empty() {
            self.notify(&t("proTools.normalizeUnavailable"), true);
            return;
        }
        let count = commands.len();
        self.flush_commit();
        self.apply(Command::Batch { commands });
        self.notify(&tf("proTools.normalizedCount", &[&count]), false);
    }

    pub fn auto_duck_music_under_speech(&mut self) {
        let timeline_clips: Vec<Clip> = self
            .timeline()
            .clips
            .iter()
            .map(|c| (**c).clone())
            .collect();
        let selected_set: HashSet<&str> = self.selection.iter().map(String::as_str).collect();
        // Music clips = selected audio clips (or all audio-only clips if none selected).
        let music_clips: Vec<Clip> = if !selected_set.is_empty() {
            timeline_clips
                .iter()
                .filter(|c| {
                    selected_set.contains(c.id.as_str())
                        && !self.locked(&c.track_id)
                        && self.clip_has_sound(c)
                })
                .cloned()
                .collect()
        } else {
            timeline_clips
                .iter()
                .filter(|c| {
                    !self.locked(&c.track_id)
                        && c.kind == model::ClipKind::Audio
                        && self.clip_has_sound(c)
                })
                .cloned()
                .collect()
        };
        if music_clips.is_empty() {
            self.notify(&t("proTools.selectMusicClipFirst"), true);
            return;
        }
        let music_ids: HashSet<&str> = music_clips.iter().map(|c| c.id.as_str()).collect();
        // Speech clips = any other sound-carrying clip (typically video dialogue or voiceover).
        let speech_clips: Vec<&Clip> = timeline_clips
            .iter()
            .filter(|c| !music_ids.contains(c.id.as_str()) && self.clip_has_sound(c))
            .collect();
        if speech_clips.is_empty() {
            self.notify(&t("proTools.noSpeechTrackFound"), true);
            return;
        }

        // Gather active speech intervals (timeline seconds).
        let mut speech_spans: Vec<(f64, f64)> = Vec::new();
        const STEP: f64 = 0.1;
        const SPEECH_THRESH: f32 = 0.035;
        for sc in &speech_clips {
            if let Some(peaks) = self.load_peaks_for_clip(sc)
                && !peaks.finest().is_empty()
            {
                let speed = sc.speed.max(0.0625);
                let level = peaks.level_for((STEP * speed) as f32);
                let steps = ((sc.duration / STEP).ceil() as usize).max(1);
                let mut open: Option<f64> = None;
                for i in 0..steps {
                    let t0 = i as f64 * STEP;
                    let t1 = ((i + 1) as f64 * STEP).min(sc.duration);
                    let (lo, hi) = level.extremes(
                        (sc.source_start + t0 * speed) as f32,
                        (sc.source_start + t1 * speed) as f32,
                    );
                    if hi.max(-lo) >= SPEECH_THRESH {
                        if open.is_none() {
                            open = Some(sc.start + t0);
                        }
                    } else if let Some(s0) = open.take() {
                        speech_spans.push((s0, sc.start + t0));
                    }
                }
                if let Some(s0) = open.take() {
                    speech_spans.push((s0, sc.start + sc.duration));
                }
            } else {
                speech_spans.push((sc.start, sc.start + sc.duration));
            }
        }
        if speech_spans.is_empty() {
            self.notify(&t("proTools.noSpeechTrackFound"), true);
            return;
        }
        // Merge nearby speech spans (< 0.45s gap) so ducking stays smooth, not pumping.
        speech_spans.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut merged: Vec<(f64, f64)> = Vec::new();
        for (s, e) in speech_spans {
            if let Some(last) = merged.last_mut()
                && s <= last.1 + 0.45
            {
                last.1 = last.1.max(e);
            } else {
                merged.push((s, e));
            }
        }

        let mut commands = Vec::new();
        let mut ducked_count = 0usize;
        const RAMP: f64 = 0.25;
        for mc in &music_clips {
            if mc.duration < 0.2 {
                continue;
            }
            let base_vol = mc.volume.max(0.25);
            let duck_vol = (base_vol * 0.22).max(0.05);
            let mut points: Vec<(f64, f64)> = Vec::new();
            for &(s, e) in &merged {
                let ov_s = s.max(mc.start);
                let ov_e = e.min(mc.start + mc.duration);
                if ov_e <= ov_s + 0.05 {
                    continue;
                }
                let pre = ((ov_s - RAMP - mc.start) / mc.duration).clamp(0.0, 1.0);
                let down = ((ov_s - mc.start) / mc.duration).clamp(0.0, 1.0);
                let hold = ((ov_e - mc.start) / mc.duration).clamp(0.0, 1.0);
                let post = ((ov_e + RAMP - mc.start) / mc.duration).clamp(0.0, 1.0);
                if pre < down - 1e-4 {
                    points.push((pre, base_vol));
                }
                points.push((down, duck_vol));
                points.push((hold, duck_vol));
                if post > hold + 1e-4 {
                    points.push((post, base_vol));
                }
            }
            if points.is_empty() {
                continue;
            }
            commands.push(Command::ClearClipKeys {
                clip_id: mc.id.clone(),
                property: KeyProperty::Volume,
            });
            for (at, value) in points {
                commands.push(Command::SetClipKey {
                    clip_id: mc.id.clone(),
                    property: KeyProperty::Volume,
                    at,
                    value,
                    ease: KeyEase::IN_OUT,
                });
            }
            ducked_count += 1;
        }
        if commands.is_empty() {
            self.notify(&t("proTools.noSpeechTrackFound"), true);
            return;
        }
        self.flush_commit();
        self.apply(Command::Batch { commands });
        self.notify(&tf("proTools.autoDuckedCount", &[&ducked_count]), false);
    }

    pub fn apply_voice_boost(&mut self) {
        let targets = self.target_clips_or_under_playhead();
        let clips: Vec<Clip> = targets
            .iter()
            .filter_map(|id| self.clip(id).cloned())
            .filter(|c| !self.locked(&c.track_id) && self.clip_has_sound(c))
            .collect();
        if clips.is_empty() {
            self.notify(&t("proTools.selectAudioOrVideoClip"), true);
            return;
        }
        let commands: Vec<Command> = clips
            .iter()
            .map(|clip| Command::UpdateClip {
                clip_id: clip.id.clone(),
                patch: ClipPatch {
                    volume: Some((clip.volume * 2.0).min(4.0)),
                    ..ClipPatch::default()
                },
            })
            .collect();
        let count = commands.len();
        self.flush_commit();
        self.apply(Command::Batch { commands });
        self.notify(&tf("proTools.voiceBoostApplied", &[&count]), false);
    }

    pub fn apply_music_bed(&mut self) {
        let targets = self.target_clips_or_under_playhead();
        let clips: Vec<Clip> = targets
            .iter()
            .filter_map(|id| self.clip(id).cloned())
            .filter(|c| !self.locked(&c.track_id) && self.clip_has_sound(c))
            .collect();
        if clips.is_empty() {
            self.notify(&t("proTools.selectAudioOrVideoClip"), true);
            return;
        }
        let commands: Vec<Command> = clips
            .iter()
            .map(|clip| {
                let fade = 1.0_f64.min(clip.duration * 0.4);
                Command::UpdateClip {
                    clip_id: clip.id.clone(),
                    patch: ClipPatch {
                        volume: Some(0.16),
                        fade_in: Some(fade),
                        fade_out: Some(fade),
                        ..ClipPatch::default()
                    },
                }
            })
            .collect();
        let count = commands.len();
        self.flush_commit();
        self.apply(Command::Batch { commands });
        self.notify(&tf("proTools.musicBedApplied", &[&count]), false);
    }

    pub fn toggle_solo_active_track(&mut self) {
        if let Some(saved) = self.solo_saved_mutes.take() {
            let commands: Vec<Command> = saved
                .into_iter()
                .map(|(track_id, muted)| Command::SetTrackFlag {
                    track_id,
                    flag: TrackFlag::Muted,
                    value: muted,
                })
                .collect();
            if !commands.is_empty() {
                self.flush_commit();
                self.apply(Command::Batch { commands });
            }
            self.notify(&t("proTools.soloOff"), false);
            return;
        }
        let targets = self.target_clips_or_under_playhead();
        let active_tracks: HashSet<String> = targets
            .iter()
            .filter_map(|id| self.clip(id).map(|c| c.track_id.clone()))
            .collect();
        if active_tracks.is_empty() {
            self.notify(&t("proTools.selectClipFirst"), true);
            return;
        }
        let saved: Vec<(String, bool)> = self
            .timeline()
            .tracks
            .iter()
            .map(|tr| (tr.id.clone(), tr.muted))
            .collect();
        let commands: Vec<Command> = saved
            .iter()
            .map(|(track_id, _)| Command::SetTrackFlag {
                track_id: track_id.clone(),
                flag: TrackFlag::Muted,
                value: !active_tracks.contains(track_id),
            })
            .collect();
        self.solo_saved_mutes = Some(saved);
        self.flush_commit();
        self.apply(Command::Batch { commands });
        self.notify(&t("proTools.soloOn"), false);
    }

    // ── Titles, Color & Workflow Automation (35–40) ──

    pub fn add_styled_title_preset(&mut self, viral_hook: bool) {
        let start = f64::from(self.playhead.max(0.0));
        let (style, duration, offset_y, toast_msg) = if viral_hook {
            (
                TextStyle {
                    content: t("proTools.viralHookSample"),
                    font_size: 0.088,
                    font_weight: 800.0,
                    text_case: TextCase::Upper,
                    color: "#ffffff".to_owned(),
                    align: TextAlign::Center,
                    stroke_width: 0.008,
                    stroke_color: "#000000".to_owned(),
                    shadow: true,
                    background: String::new(),
                    ..TextStyle::default()
                },
                2.5,
                Some(0.0),
                t("proTools.viralHookAdded"),
            )
        } else {
            (
                TextStyle {
                    content: t("proTools.lowerThirdSample"),
                    font_size: 0.048,
                    font_weight: 700.0,
                    color: "#ffffff".to_owned(),
                    align: TextAlign::Left,
                    shadow: true,
                    background: "#0f172acc".to_owned(),
                    ..TextStyle::default()
                },
                3.0,
                Some(0.34),
                t("proTools.lowerThirdAdded"),
            )
        };
        self.flush_commit();
        self.apply(Command::AddTextClip {
            track_id: None,
            above: true,
            start,
            style: Some(style),
            duration: Some(duration),
            offset_y,
        });
        self.notify(&toast_msg, false);
    }

    pub fn toggle_teal_orange_grade(&mut self) {
        self.toggle_visual_effect_pack(
            &["concat.teal-orange", "concat.vignette"],
            t("proTools.tealOrangeApplied"),
            t("proTools.tealOrangeRemoved"),
        );
    }

    pub fn strip_all_effects_and_reset(&mut self) {
        let targets = self.target_clips_or_under_playhead();
        let clips: Vec<Clip> = targets
            .iter()
            .filter_map(|id| self.clip(id).cloned())
            .filter(|c| !self.locked(&c.track_id))
            .collect();
        if clips.is_empty() {
            self.notify(&t("proTools.selectClipFirst"), true);
            return;
        }
        let mut commands = Vec::new();
        for clip in &clips {
            commands.push(Command::SetClipTransform {
                clip_id: clip.id.clone(),
                scale: Some(1.0),
                offset_x: Some(0.0),
                offset_y: Some(0.0),
                rotation: Some(0.0),
                stretch_x: Some(1.0),
                stretch_y: Some(1.0),
            });
            commands.push(Command::UpdateClip {
                clip_id: clip.id.clone(),
                patch: ClipPatch {
                    volume: Some(1.0),
                    fade_in: Some(0.0),
                    fade_out: Some(0.0),
                    opacity: Some(1.0),
                    flip_h: Some(false),
                    flip_v: Some(false),
                    blend: Some(String::new()),
                    crop: Some(None),
                    motion: Some(None),
                    transition_in: Some(None),
                    video_effects: Some(Vec::new()),
                    filters: Some(Vec::new()),
                    ..ClipPatch::default()
                },
            });
            for property in KeyProperty::ALL {
                commands.push(Command::ClearClipKeys {
                    clip_id: clip.id.clone(),
                    property,
                });
            }
        }
        let count = clips.len();
        self.flush_commit();
        self.apply(Command::Batch { commands });
        self.notify(&tf("proTools.strippedFxCount", &[&count]), false);
    }

    pub fn match_timeline_to_clip(&mut self) {
        let candidate_clip = self
            .target_clips_or_under_playhead()
            .into_iter()
            .filter_map(|id| self.clip(&id).cloned())
            .find(|c| c.kind == model::ClipKind::Video && !c.media_id.is_empty())
            .or_else(|| {
                self.timeline()
                    .clips
                    .iter()
                    .find(|c| c.kind == model::ClipKind::Video && !c.media_id.is_empty())
                    .map(|c| (**c).clone())
            });
        let Some(clip) = candidate_clip else {
            self.notify(&t("proTools.noVideoClipToMatch"), true);
            return;
        };
        let Some(media_item) = self.project().media_by_id(&clip.media_id).cloned() else {
            self.notify(&t("proTools.noVideoClipToMatch"), true);
            return;
        };
        let (Some(w), Some(h)) = (media_item.width, media_item.height) else {
            self.notify(&t("proTools.noVideoClipToMatch"), true);
            return;
        };
        let (rate_num, rate_den) = media_item
            .frame_rate_fraction
            .as_deref()
            .and_then(|frac| {
                let (n, d) = frac.split_once('/')?;
                let num: i64 = n.trim().parse().ok()?;
                let den: i64 = d.trim().parse().ok()?;
                (num > 0 && den > 0).then_some((num, den))
            })
            .or_else(|| {
                media_item.frame_rate.filter(|r| *r > 1.0).map(|r| {
                    let rounded = r.round() as i64;
                    if (r - 29.97).abs() < 0.05 {
                        (30000, 1001)
                    } else if (r - 23.976).abs() < 0.05 {
                        (24000, 1001)
                    } else if (r - 59.94).abs() < 0.05 {
                        (60000, 1001)
                    } else {
                        (rounded.max(1), 1)
                    }
                })
            })
            .unwrap_or((30, 1));
        let timeline_id = self.timeline().id.clone();
        let current = self.timeline().video.clone();
        let video = VideoSettings {
            width: (w.max(2)) & !1,
            height: (h.max(2)) & !1,
            rate_num,
            rate_den,
            color_space: current.color_space,
            canvas: current.canvas,
        };
        let fps = (rate_num as f64 / rate_den as f64).round() as i64;
        self.flush_commit();
        self.apply(Command::SetTimelineVideo { timeline_id, video });
        let summary = format!("{w}x{h} @ {fps} fps");
        self.notify(&tf("proTools.matchedTimeline", &[&summary]), false);
    }

    pub fn clean_empty_tracks_and_tighten(&mut self) {
        let timeline = self.timeline();
        let used_tracks: HashSet<&str> = timeline
            .clips
            .iter()
            .map(|c| c.track_id.as_str())
            .collect();
        let total_tracks = timeline.tracks.len();
        let mut removable: Vec<String> = timeline
            .tracks
            .iter()
            .filter(|tr| !self.locked(&tr.id) && !used_tracks.contains(tr.id.as_str()))
            .map(|tr| tr.id.clone())
            .collect();
        // Always leave at least one track on the timeline.
        if removable.len() >= total_tracks && !removable.is_empty() {
            removable.pop();
        }
        let mut moves = Vec::new();
        for track in &timeline.tracks {
            if self.locked(&track.id) {
                continue;
            }
            let mut track_clips: Vec<&Clip> = timeline
                .clips
                .iter()
                .filter(|c| c.track_id == track.id)
                .map(AsRef::as_ref)
                .collect();
            track_clips.sort_by(|a, b| a.start.total_cmp(&b.start));
            let mut cursor = 0.0_f64;
            for clip in track_clips {
                if clip.start > cursor + 1e-3 {
                    moves.push(ClipMove {
                        clip_id: clip.id.clone(),
                        track_id: track.id.clone(),
                        start: cursor,
                    });
                }
                cursor += clip.duration;
            }
        }
        if removable.is_empty() && moves.is_empty() {
            self.notify(&t("proTools.timelineAlreadyClean"), false);
            return;
        }
        let removed_count = removable.len();
        let moved_count = moves.len();
        let mut commands = Vec::new();
        if !moves.is_empty() {
            commands.push(Command::MoveClips { moves });
        }
        for track_id in removable {
            commands.push(Command::RemoveTrack { track_id });
        }
        self.flush_commit();
        self.apply(Command::Batch { commands });
        self.notify(
            &tf("proTools.cleanedTimelineSummary", &[&removed_count, &moved_count]),
            false,
        );
    }

    // ── helpers ──

    fn load_peaks_for_clip(&self, clip: &Clip) -> Option<Arc<Pyramid>> {
        let key = art_key(&clip.media_id, clip.audio_stream);
        self.peaks.get(&key).cloned().or_else(|| {
            let media_item = self.project().media_by_id(&clip.media_id)?;
            let project_path = self.session.as_ref().map(|s| s.path());
            concat_host::media::peaks(&media_item.path, clip.audio_stream, project_path)
                .ok()
                .map(|p| Arc::new(Pyramid::of(p)))
        })
    }

    fn toggle_visual_effect_pack(
        &mut self,
        effect_ids: &[&str],
        applied_msg: String,
        removed_msg: String,
    ) {
        let targets = self.target_clips_or_under_playhead();
        let clips: Vec<Clip> = targets
            .iter()
            .filter_map(|id| self.clip(id).cloned())
            .filter(|c| !self.locked(&c.track_id) && c.kind.is_visual())
            .collect();
        if clips.is_empty() {
            self.notify(&t("proTools.selectVisualClipFirst"), true);
            return;
        }
        let all_present = clips.iter().all(|c| {
            effect_ids
                .iter()
                .all(|id| c.video_effects.iter().any(|fx| fx.id == *id))
        });
        let commands: Vec<Command> = clips
            .iter()
            .map(|clip| {
                let mut effects = clip.video_effects.clone();
                if all_present {
                    effects.retain(|fx| !effect_ids.contains(&fx.id.as_str()));
                } else {
                    for id in effect_ids {
                        if !effects.iter().any(|fx| fx.id == *id) {
                            effects.push(AppliedFilter::new((*id).to_owned()));
                        }
                    }
                }
                Command::UpdateClip {
                    clip_id: clip.id.clone(),
                    patch: ClipPatch {
                        video_effects: Some(effects),
                        ..ClipPatch::default()
                    },
                }
            })
            .collect();
        self.flush_commit();
        self.apply(Command::Batch { commands });
        self.notify(if all_present { &removed_msg } else { &applied_msg }, false);
    }

    fn target_clips_or_under_playhead(&self) -> Vec<String> {
        if !self.selection.is_empty() {
            return self.selection.clone();
        }
        if let Some(target) = &self.menu_target {
            if self.clip(target).is_some() {
                return vec![target.clone()];
            }
        }
        let at = f64::from(self.playhead);
        self.timeline()
            .clips
            .iter()
            .filter(|clip| {
                !self.locked(&clip.track_id)
                    && clip.start <= at
                    && at < clip.start + clip.duration
            })
            .max_by_key(|clip| -self.row_of(&clip.track_id))
            .map(|clip| vec![clip.id.clone()])
            .unwrap_or_default()
    }
}

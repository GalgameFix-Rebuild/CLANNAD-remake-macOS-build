//! On-demand interaction snapshots. No per-frame logging or playback mutation.
use super::{Action, Scene, Signal, Ui, View, contains, resource_scene};
use crate::render::PresentedArtwork;
use clannad_remake::direction::Gate;
use serde::Deserialize;
use std::{collections::HashMap, fmt::Write as _, io::Write, time::Instant};
use winit::event::MouseButton;

#[derive(Deserialize)]
struct Location {
    file: String,
    line: u64,
}
impl Location {
    fn label(&self) -> String {
        format!("{}:{}", self.file, self.line)
    }
}
#[derive(Deserialize)]
struct Event {
    kind: String,
    source: Option<Location>,
    node_id: Option<String>,
    text_id: Option<u64>,
    clip_id: Option<String>,
    voice_id: Option<String>,
    actor_code: Option<i32>,
    effect_id: Option<i32>,
    engine_wipe_id: Option<i32>,
}
#[derive(Deserialize)]
struct Layer {
    object_offset: usize,
    object_number: usize,
    source_fields: HashMap<String, Location>,
}
#[derive(Deserialize)]
struct Group {
    index: usize,
    layers: Vec<Layer>,
}
#[derive(Deserialize)]
struct Score {
    steps: Vec<Event>,
    psc_definitions: Vec<Group>,
}
#[derive(Deserialize)]
struct AudioAsset {
    output: String,
    source_audio: String,
}

pub(super) struct Logger {
    sequence: u64,
    started: Instant,
    verbose_audio: bool,
    events: Vec<Event>,
    messages: HashMap<String, usize>,
    voices: HashMap<String, usize>,
    layers: HashMap<(usize, usize), Layer>,
    audio_sources: HashMap<String, String>,
}
impl Logger {
    pub(super) fn new() -> anyhow::Result<Self> {
        let score: Score =
            serde_json::from_str(include_str!("../../assets/direction/opening.json"))?;
        let assets: Vec<AudioAsset> =
            serde_json::from_str(include_str!("../../assets/audio/provenance.json"))?;
        let mut messages = HashMap::new();
        let mut voices = HashMap::new();
        for (i, event) in score.steps.iter().enumerate() {
            if let Some(id) = &event.node_id {
                messages.insert(id.clone(), i);
            }
            if let Some(id) = &event.clip_id {
                voices.insert(id.clone(), i);
            }
        }
        Ok(Self {
            sequence: 0,
            started: Instant::now(),
            verbose_audio: false,
            events: score.steps,
            messages,
            voices,
            layers: score
                .psc_definitions
                .into_iter()
                .flat_map(|g| {
                    g.layers
                        .into_iter()
                        .map(move |layer| ((g.index, layer.object_offset), layer))
                })
                .collect(),
            audio_sources: assets
                .into_iter()
                .map(|a| (a.output, a.source_audio))
                .collect(),
        })
    }
}

impl Ui {
    pub fn enable_verbose_audio_diagnostics(&mut self) {
        self.diagnostics.verbose_audio = true;
    }

    pub fn mouse_pressed(&mut self, button: MouseButton) {
        if self.hd_import.help { return; }
        if self.is_fast_forwarding() {
            self.stop_skipping();
            self.inputs.skip_clicks.insert(button);
            return;
        }
        // A release can be lost when the window loses focus.
        self.inputs.skip_clicks.remove(&button);
        if button == MouseButton::Left && self.view == View::Timeline {
            self.timeline.press(self.cursor);
            return;
        }
        if button == MouseButton::Left && self.gallery_compare_press() {
            return;
        }
        if button == MouseButton::Left && self.start_music_drag() {
            return;
        }
        if button == MouseButton::Left {
            if self
                .text_search_rect()
                .is_some_and(|rect| !contains(rect, self.cursor))
            {
                self.blur_text_search();
            }
            self.slider_pressed();
        }
        if self.view != View::Play
            || (button == MouseButton::Left
                && self.buttons.iter().any(|b| contains(b.rect, self.cursor)))
        {
            return;
        }
        if let Some(input) = crate::bindings::mouse(button) {
            if self.hold_skip_input(input, super::HeldInput::Mouse(button)) {
                self.inputs.skip_clicks.insert(button);
                return;
            }
            if matches!(self.mapped_action(input), Some(Action::ToggleDialogue)) {
                self.toggle_dialogue();
            }
        }
    }

    /// One snapshot per release, including actions already handled on press.
    pub fn mouse_released(&mut self, button: MouseButton, artwork: &[PresentedArtwork]) -> Signal {
        self.mouse_released_into(button, artwork, &mut std::io::stdout().lock())
    }

    fn mouse_released_into(
        &mut self,
        button: MouseButton,
        artwork: &[PresentedArtwork],
        output: &mut impl Write,
    ) -> Signal {
        if self.hd_import.help {
            if button == MouseButton::Left { self.hd_help_click(); }
            return Signal::None;
        }
        let skip_click = self.inputs.skip_clicks.remove(&button);
        if !skip_click && button == MouseButton::Left && self.view == View::Timeline && self.timeline.release() {
            return Signal::None;
        }
        let gallery_compared = button == MouseButton::Left && self.cg_gallery.release_mouse();
        let music_dragged = button == MouseButton::Left && self.end_music_drag();
        let before_view = self.view;
        let before_node = self.engine.node().id.clone();
        let before_cursor = self.director.cursor();
        let before_hidden = self.hidden;
        let before_complete = self.complete();
        let slider_target = self.panel.dragging.map(|slider| slider.target);
        let slider_released = button == MouseButton::Left && self.finish_slider();
        self.release_input(super::HeldInput::Mouse(button));
        let open_review = self.view == View::Timeline
            && self.timeline.double_clicked_node_word(button == MouseButton::Left && !skip_click, self.cursor);
        let hit = (button == MouseButton::Left && self.menu.pointer_ready())
            .then(|| {
                if open_review {
                    return Some(Action::Open(View::Continue));
                }
                if self.view == View::Timeline
                    && let Some(control) = self.timeline.pending_double_click(self.cursor)
                {
                    return Some(Action::Timeline(control));
                }
                self.buttons
                    .iter()
                    .rev()
                    .find(|b| contains(b.rect, self.cursor))
                    .map(|b| b.action.clone())
            })
            .flatten();
        let input = crate::bindings::mouse(button);
        let action = match button {
            _ if skip_click => None,
            MouseButton::Left if music_dragged || gallery_compared => None,
            MouseButton::Left if slider_released => slider_target.map(Action::Slider),
            MouseButton::Left if self.view == View::Title && !self.title.ready() => {
                Some(Action::SkipTitle)
            }
            MouseButton::Left if !self.menu.pointer_ready() => None,
            _ if self.inputs.edit.is_some() => {
                let edit = self.inputs.edit.as_ref().unwrap();
                match hit {
                    Some(Action::Binding(super::BindingAction::Edit(group, slot)))
                        if group == edit.group && slot == edit.slot =>
                    {
                        Some(Action::Binding(super::BindingAction::Input(
                            "MouseLeft".into(),
                        )))
                    }
                    Some(action) => Some(action),
                    None => input.map(|i| Action::Binding(super::BindingAction::Input(i.into()))),
                }
            }
            _ if hit.is_some() => hit,
            _ if self.view == View::Play => match input.and_then(|i| self.mapped_action(i)) {
                Some(Action::ToggleDialogue) => None, // Already handled on press.
                Some(Action::Advance)
                    if button != MouseButton::Left
                        && !self.director.choice_options().is_empty() =>
                {
                    self.choices.focused(self.cursor).map(Action::Choice)
                }
                mapped => mapped,
            },
            _ if self.view != View::Title
                && input
                    .and_then(|i| self.settings.bindings.owner(i))
                    .is_some_and(|(group, _)| group == crate::bindings::Shortcut::Pause) =>
            {
                Some(Action::Back)
            }
            _ => None,
        };
        if self.view == View::Load && !matches!(action, Some(Action::PickArchive(_))) {
            self.archive.cancel_double_click();
        }
        let signal = action.clone().map_or(Signal::None, |a| self.perform(a));
        let result = if skip_click {
            "skip_click_consumed"
        } else if music_dragged {
            "music_dragged"
        } else if action.is_none() {
            "ignored"
        } else if self.view != before_view {
            "view_changed"
        } else if self.engine.node().id != before_node {
            "node_changed"
        } else if before_hidden && !self.hidden {
            "dialogue_shown"
        } else if !before_complete && self.complete() {
            "text_revealed"
        } else if self.director.cursor() != before_cursor {
            "timeline_advanced"
        } else if matches!(action, Some(Action::Advance))
            && matches!(
                self.director.gate,
                Gate::Time {
                    interruptible: false,
                    ..
                }
            )
        {
            "blocked_wait"
        } else {
            "handled"
        };
        self.diagnostics.sequence += 1;
        let report = self.interaction_report(
            button,
            action.as_ref(),
            result,
            before_view,
            &before_node,
            artwork,
        );
        // Diagnostics must not terminate gameplay if a pipe/terminal is closed.
        let _ = output.write_all(report.as_bytes());
        let _ = output.flush();
        signal
    }

    fn interaction_report(
        &self,
        button: MouseButton,
        action: Option<&Action>,
        result: &str,
        before_view: View,
        before_node: &str,
        artwork: &[PresentedArtwork],
    ) -> String {
        let logger = &self.diagnostics;
        let node = self.engine.node();
        let director = &self.director;
        let now = director.now_ms;
        let mut out = String::new();
        let _ = writeln!(
            out,
            "[CLICK #{}] button={button:?} action={} result={result} pointer=({:.1},{:.1}) uptime_ms={}",
            logger.sequence,
            action.map_or_else(|| "none".into(), |a| format!("{a:?}")),
            self.cursor.0,
            self.cursor.1,
            logger.started.elapsed().as_millis()
        );
        let _ = writeln!(
            out,
            "  view={before_view:?}->{:?} story_node={before_node:?}->{:?} story={:?}",
            self.view, node.id, self.engine.story.id
        );
        let _ = write!(out, "  shown_art=[");
        for (index, art) in artwork.iter().enumerate() {
            let path = art
                .path
                .strip_prefix("assets/art/")
                .or_else(|| art.path.strip_prefix("assets\\art\\"))
                .unwrap_or(art.path);
            let separator = if index == 0 { "" } else { ", " };
            let _ = write!(out, "{separator}{path}:{}", art.variant);
        }
        let _ = writeln!(out, "]");
        if let Some(event) = logger
            .messages
            .get(&node.id)
            .and_then(|i| logger.events.get(*i))
        {
            let _ = writeln!(
                out,
                "  node_source={} text_id={} node_scene={:?} speaker={:?} text={:?}",
                location(event.source.as_ref()),
                optional(event.text_id),
                node.scene,
                node.speaker,
                node.text
            );
        }
        let cursor = director.cursor();
        let event = cursor.checked_sub(1).and_then(|i| logger.events.get(i));
        let _ = writeln!(
            out,
            "  timeline={cursor}/{} time_ms={now} event={} source={} gate={:?}",
            logger.events.len(),
            event.map_or("not_started", |e| e.kind.as_str()),
            location(event.and_then(|e| e.source.as_ref())),
            director.gate
        );
        if let Gate::Time {
            until_ms,
            interruptible,
            ..
        } = director.gate
        {
            let _ = writeln!(
                out,
                "  wait_remaining_ms={} interruptible={interruptible}",
                until_ms.saturating_sub(now)
            );
        }
        let _ = writeln!(
            out,
            "  dialogue_message={:?} complete={} hidden={} auto={} window={} opacity={:.3}",
            director.state.message.as_deref().unwrap_or("none"),
            self.complete(),
            self.hidden,
            self.automatic,
            director.state.window.style,
            director.state.window.opacity(now)
        );
        if self.title_background() {
            let _ = writeln!(
                out,
                "  render title asset={} cg=none",
                self.title_art().path
            );
            let _ = writeln!(
                out,
                "  title original={} wordmark=assets/branding/clannad-wordmark.png ruby=assets/branding/clannad-ruby.png elapsed_ms={} ready={} selected={} source=_system_title.ss:728",
                self.title_art().resource,
                self.title.elapsed_ms,
                self.title.ready(),
                self.title.selection
            );
        } else {
            let transition = director
                .state
                .transition
                .as_ref()
                .filter(|t| t.progress(now) < 1.);
            let base = transition.map_or(director.state.resource.as_str(), |t| t.from.as_str());
            let _ = writeln!(out, "  render base {}", resource(base));
            if let Some(calendar) = director
                .state
                .calendar
                .as_ref()
                .or_else(|| transition.and_then(|t| t.from_calendar.as_ref()))
            {
                let fade = if director.state.calendar.is_some() {
                    1.
                } else {
                    transition.map_or(1., |t| 1. - t.progress(now))
                };
                let asset = clannad_remake::assets::art(&calendar.illustration)
                    .map_or("missing", |a| a.path);
                let _ = writeln!(
                    out,
                    "  calendar id={} background={} binding=procedural:calendar_paper illustration={} asset={} date_resource={} label={:?} paper_alpha={:.3} illustration_alpha={:.3} date_x={:.1} date_visible={} source=_CL_forCLANNAD.ss:600",
                    calendar.id,
                    if calendar.id.starts_with('B') {
                        "SCLBB00"
                    } else {
                        "SCLAB00"
                    },
                    calendar.illustration,
                    asset,
                    calendar.date_resource,
                    calendar.label,
                    calendar.background_opacity(now) * fade,
                    calendar.illustration_opacity(now) * fade,
                    794. + calendar.date_offset(now),
                    calendar.parts_started_ms.is_some()
                );
            }
            for (i, portrait) in director.state.portraits.iter().enumerate() {
                let binding =
                    clannad_remake::assets::portrait_art(portrait, &director.state.resource)
                        .map_or("text:source_title_card", |a| a.path);
                let _ = writeln!(
                    out,
                    "  portrait layer={} resource={} asset={} position=center",
                    i, portrait, binding
                );
            }
            let _ = writeln!(
                out,
                "  chapter={} date_badge_visible={} flags={:?} choice_count={} review_mode={} shake={:?}",
                director.state.date,
                self.settings.show_date && director.state.date_visible(),
                director.state.flags,
                director.choice_options().len(),
                self.review_mode,
                director.state.shake
            );
            let _ = writeln!(
                out,
                "  stage filter={} character_tone={} motion={:?} delayed_portrait={:?} return_stack={:?}",
                director.state.filter_mode,
                director.state.flags.get("@キャラ色").copied().unwrap_or(0),
                director.state.portrait_motion,
                director.state.portrait_change,
                director.state.return_stack
            );
            let effects = &director.state.effects;
            let _ = writeln!(
                out,
                "  ambient_envelopes={:?} botan_gan={:?}",
                effects.ambient, effects.botan
            );
            let _ = writeln!(
                out,
                "  prepared_background={:?} pending={} message_clear={} instant={} fantasy={:?} combo={:?}",
                effects.background_name,
                effects.background_changed,
                effects.message_clear,
                effects.message_instant,
                effects.fantasy_title,
                effects.combo
            );
            let _ = writeln!(
                out,
                "  baseball_credits={:?} light_release={:?}",
                effects.baseball_credits, effects.light_release
            );
            let _ = writeln!(
                out,
                "  movie={:?} route_credits={:?} light_gain={:?} cursor_hidden={}",
                effects.movie, effects.route_credits, effects.light_gain, effects.cursor_hidden
            );
            let _ = writeln!(out, "  movie_fade_to_white={:?}", effects.movie_fade_to_white);
            if effects.movie.as_ref().is_some_and(|m| m.resource == "SZZC") { let _ = writeln!(out, "  memory_captions={:?}", effects.graphic_captions); }
            if let Some((id,start))=&effects.caption_voice {let _=writeln!(out,"  caption_voice={id} started_ms={start} elapsed_ms={}",now.saturating_sub(*start));}
            if let Some(start) = effects.true_credits {
                let elapsed=now.saturating_sub(start);
                let picture = clannad_remake::movies::TV_FILM.picture_at(elapsed);
                let _ = writeln!(out, "  true_credits=Some({start}) elapsed_ms={elapsed} movie=TV_ENDING picture={picture} true_credits_skip_fade={:?}", effects.true_credits_skip_fade);
            }
            if let Some(movie) = &effects.movie {
                let index = clannad_remake::movies::frame_index(&movie.resource, now.saturating_sub(movie.started_ms));
                let _ = writeln!(out, "  render overlay resource={} frame={index} asset={}", movie.resource, clannad_remake::movies::frame_file(&movie.resource, index));
            }
            if let Some(start) = effects.route_credits {
                if clannad_remake::credits::misae_prelude(&director.state.flags) && now.saturating_sub(start) < 10000 {
                    let _ = writeln!(out, "  route_credits prelude=BG043B caption=FGMS15");
                }
                for sheet in clannad_remake::credits::SchoolRoll::from_flags(&director.state.flags).sheets {
                    let _ = writeln!(
                        out,
                        "  render overlay {}",
                        resource(sheet)
                    );
                }
            }
            if effects.light_gain.is_some() {
                let _ = writeln!(
                    out,
                    "  render overlay {}",
                    resource(effects.light_gain_resource.as_deref().unwrap_or("SHGET00"))
                );
            }
            if effects.combo.visible {
                let _ = writeln!(out, "  performance portrait {}", resource("CGSH30"));
            }
            if let Some(slide) = &effects.combo.slide {
                let _ = writeln!(out, "  performance slide {}", resource(slide));
            }
            if let Some(t) = transition {
                let _ = writeln!(
                    out,
                    "  transition from=[{}] to=[{}] alpha={:.3} duration_ms={} elapsed_ms={} effect={} native_wipe={}",
                    resource(&t.from),
                    resource(&t.to),
                    t.progress(now),
                    t.duration_ms,
                    now.saturating_sub(t.started_ms),
                    optional(event.and_then(|e| e.effect_id)),
                    optional(event.and_then(|e| e.engine_wipe_id))
                );
            }
            let mut layers = Vec::new();
            for active in &director.state.psc {
                if let Some(group) = director.psc_definition(active.index) {
                    for layer in &group.layers {
                        layers.push((active, layer));
                    }
                }
            }
            layers.sort_by_key(|(_, layer)| layer.object_offset);
            for (active, layer) in layers {
                let elapsed = now.saturating_sub(active.started_ms);
                let meta = logger.layers.get(&(active.index, layer.object_offset));
                if let Some(frame) =
                    self.animations
                        .sample(&layer.animation, layer.start_set, elapsed)
                {
                    let _ = writeln!(
                        out,
                        "  layer psc={} object={} resource={} binding={} gan={} set={} pattern={} elapsed_ms={} drawn={} xy_original=({},{}) tr={} z={} blend={} source={}",
                        active.index,
                        optional(meta.map(|m| m.object_number)),
                        layer.resource,
                        layer_binding(&layer.resource),
                        layer.animation,
                        layer.start_set,
                        frame.pattern,
                        elapsed,
                        layer.visible && frame.pattern >= 0 && frame.tr_byte > 0,
                        layer.position[0] + frame.x,
                        layer.position[1] + frame.y,
                        frame.tr_byte,
                        frame.z,
                        layer.blend_id,
                        location(meta.and_then(|m| m.source_fields.get("resource")))
                    );
                } else {
                    let _ = writeln!(
                        out,
                        "  layer psc={} resource={} gan={} set={} status=missing_animation_or_set",
                        active.index, layer.resource, layer.animation, layer.start_set
                    );
                }
            }
        }
        if logger.verbose_audio {
            self.write_verbose_audio_report(&mut out);
        } else {
            self.write_audio_summary(&mut out);
        }
        if let Some((notice, _)) = &self.toast {
            let _ = writeln!(out, "  notice={notice:?}");
        }
        out.push('\n');
        out
    }

    fn write_audio_summary(&self, out: &mut String) {
        if !self.audio.available() {
            let _ = writeln!(out, "  audio device=unavailable");
            return;
        }
        let tracks = self.audio.diagnostics();
        let mut current = tracks
            .iter()
            .filter(|track| matches!(track.state, "playing" | "not_loaded"))
            .peekable();
        if current.peek().is_none() {
            let _ = writeln!(out, "  audio idle");
            return;
        }
        out.push_str("  audio");
        for track in current {
            let _ = write!(out, " {}={}", track.channel, track.id);
            if track.state == "not_loaded" {
                out.push_str("(not_loaded)");
            }
        }
        out.push('\n');
    }

    fn write_verbose_audio_report(&self, out: &mut String) {
        let logger = &self.diagnostics;
        let director = &self.director;
        let now = director.now_ms;
        let _ = writeln!(
            out,
            "  audio device={} score_bgm={:?} score_gain={:.3}",
            if self.audio.available() {
                "available"
            } else {
                "unavailable"
            },
            director.state.music.resource.as_deref().unwrap_or("none"),
            director.state.music.gain(now)
        );
        let tracks = self.audio.diagnostics();
        let mut channels = vec![
            "bgm",
            "voice",
            "ambience",
            "sfx",
            "preview",
            "preview_music",
        ];
        // Original script PCM/ambient buses are separate from UI sound effects.
        // Include only active extra buses so their playback can be inspected.
        for track in &tracks {
            if !channels.contains(&track.channel) {
                channels.push(track.channel);
            }
        }
        for channel in channels {
            let mut matching = tracks.iter().filter(|t| t.channel == channel).peekable();
            if matching.peek().is_none() {
                let _ = writeln!(out, "  audio {channel}=none");
            }
            for track in matching {
                let _ = write!(
                    out,
                    "  audio {channel} id={} asset={} original={} state={} position_ms={} volume={:.3}",
                    track.id,
                    track.asset,
                    logger
                        .audio_sources
                        .get(&track.asset)
                        .map_or("unknown", String::as_str),
                    track.state,
                    track.position_ms,
                    track.volume
                );
                if channel == "voice" {
                    if let Some(meta) = logger
                        .voices
                        .get(track.id)
                        .and_then(|i| logger.events.get(*i))
                    {
                        let _ = write!(
                            out,
                            " voice_id={} actor={} source={}",
                            meta.voice_id.as_deref().unwrap_or("unknown"),
                            optional(meta.actor_code),
                            location(meta.source.as_ref())
                        );
                    }
                }
                out.push('\n');
            }
        }
    }
}

fn location(source: Option<&Location>) -> String {
    source.map_or_else(|| "none".into(), Location::label)
}
fn optional<T: std::fmt::Display>(value: Option<T>) -> String {
    value.map_or_else(|| "none".into(), |v| v.to_string())
}
fn resource(name: &str) -> String {
    if name == "AKA" {
        return "resource=AKA scene=SolidRed cg=none asset=procedural:red".into();
    }
    format!(
        "resource={name} scene={:?} cg={} asset={}",
        resource_scene(name),
        if name.to_ascii_uppercase().starts_with("FG") {
            name
        } else {
            "none"
        },
        clannad_remake::assets::art(name)
            .map_or_else(|| scene_asset(resource_scene(name)), |a| a.path)
    )
}
fn scene_asset(scene: Scene) -> &'static str {
    match scene {
        Scene::Black => "procedural:black",
        Scene::White => "procedural:white",
        Scene::Hill => "assets/art/hill.png",
        Scene::Snow => "assets/art/opening-v3/snow.png",
        Scene::Road => "assets/art/opening-v3/road.png",
        Scene::Gate => "assets/art/opening-v3/gate.png",
        Scene::Sky => "assets/art/opening-v3/sky.png",
        Scene::NagisaA => "assets/art/opening-v3/nagisa-a.png",
        Scene::NagisaB => "assets/art/opening-v3/nagisa-b.png",
        Scene::NagisaC => "assets/art/opening-v3/nagisa-c.png",
        Scene::NagisaD => "assets/art/opening-v3/nagisa-d.png",
        Scene::NagisaE => "assets/art/opening-v4/nagisa-e.png",
        Scene::Uphill => "assets/art/opening-v4/uphill.png",
        Scene::Chapter => "dynamic:chapter_asset",
    }
}
fn layer_binding(name: &str) -> &'static str {
    match name.to_ascii_uppercase().as_str() {
        "SPSCKEY00" => scene_asset(Scene::Sky),
        "SPSCKEY20" => "procedural:sun_glow",
        "SPSCKEY30" => "procedural:lens_ring",
        "SPSCKEY10" => crate::render::KEY_PRESENTED_ASSET,
        r if r.starts_with("SPSCLT") => "procedural:glint",
        r if r.starts_with("SPSCLN") => "procedural:credit_line",
        _ => "text:credits",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Capture {
        bytes: Vec<u8>,
        flushed: bool,
    }
    impl Write for Capture {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.bytes.extend_from_slice(bytes);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            self.flushed = true;
            Ok(())
        }
    }
    fn ui() -> Ui {
        Ui::new(std::env::temp_dir().join("clannad-click-diagnostics-tests")).unwrap()
    }

    #[test]
    fn skip_click_consumes_the_press_and_release_over_the_scene_and_toolbar() {
        let (mut ui, path) = super::super::tests::temporary_ui("skip-click");
        ui.perform(Action::Jump("hill.question".into()));
        ui.director.tick(500);
        ui.reveal_all = false;
        ui.frame();
        let button_center = |action: fn(&Action) -> bool| {
            let [x, y, w, h] = ui.buttons.iter().find(|b| action(&b.action)).unwrap().rect;
            (x + w / 2., y + h / 2.)
        };
        let save = button_center(|a| matches!(a, Action::Open(View::Save)));
        let skip = button_center(|a| matches!(a, Action::Skip));
        let scene = (400., 300.);
        let before = ui.director.snapshot();
        for (button, point) in [
            (MouseButton::Left, scene),
            (MouseButton::Left, save),
            (MouseButton::Left, skip),
            (MouseButton::Middle, scene),
            (MouseButton::Right, scene),
        ] {
            ui.perform(Action::Skip);
            ui.pointer_moved(point);
            ui.mouse_pressed(button);
            assert!(!ui.is_fast_forwarding());
            ui.update_skipping();
            ui.mouse_released_into(button, &[], &mut std::io::sink());
            assert_eq!(ui.view, View::Play);
            assert!(!ui.is_fast_forwarding() && !ui.reveal_all && !ui.hidden);
            assert_eq!(ui.director.snapshot(), before);
        }
        ui.pointer_moved(save);
        ui.mouse_pressed(MouseButton::Left);
        ui.mouse_released_into(MouseButton::Left, &[], &mut std::io::sink());
        assert_eq!(ui.view, View::Save);
        std::fs::remove_dir_all(path).ok();
    }

    #[test]
    fn skip_click_cancels_held_ctrl_and_preserves_a_pending_choice() {
        use winit::keyboard::KeyCode;
        let (mut ui, path) = super::super::tests::temporary_ui("skip-click-choice");
        ui.perform(Action::Jump("chapter1.02520".into()));
        ui.perform(Action::Advance);
        ui.tick_choices(220);
        ui.frame();
        let [x, y, w, h] = ui.buttons.iter()
            .find(|b| matches!(b.action, Action::Choice(0))).unwrap().rect;
        ui.pointer_moved((x + w / 2., y + h / 2.));
        let ctrl = super::super::HeldInput::Key(KeyCode::ControlLeft.into());
        assert!(ui.hold_skip_input("Ctrl", ctrl));
        let before = ui.director.snapshot();
        ui.mouse_pressed(MouseButton::Left);
        ui.mouse_released_into(MouseButton::Left, &[], &mut std::io::sink());
        assert!(!ui.skip_held && ui.inputs.held.is_empty());
        assert_eq!(ui.director.snapshot(), before);
        ui.release_input(ctrl);

        // A choice that has already stopped fast-forward accepts its first click.
        assert!(ui.hold_skip_input("Ctrl", ctrl));
        ui.update_skipping();
        assert!(!ui.is_fast_forwarding());
        ui.mouse_pressed(MouseButton::Left);
        ui.mouse_released_into(MouseButton::Left, &[], &mut std::io::sink());
        assert_ne!(ui.director.snapshot(), before);
        std::fs::remove_dir_all(path).ok();
    }

    #[test]
    fn middle_press_toggles_dialogue_once_without_advancing_or_revealing_text() {
        let (mut ui, path) = super::super::tests::temporary_ui("middle-hide-dialogue");
        ui.perform(Action::Jump("hill.question".into()));
        ui.director.tick(500);
        ui.reveal_all = false;
        let before = ui.director.snapshot();
        let node = ui.engine.node().id.clone();
        ui.mouse_pressed(MouseButton::Middle);
        assert!(ui.hidden && !ui.reveal_all);
        assert!(!ui.frame().text.iter().any(|t| t.id.starts_with("dialogue")));
        let mut output = Vec::new();
        ui.mouse_released_into(MouseButton::Middle, &[], &mut output);
        assert!(ui.hidden); // A physical click must toggle on press only.
        ui.menu_key(&winit::keyboard::Key::Character("h".into()));
        assert!(!ui.hidden);
        ui.mouse_pressed(MouseButton::Middle);
        assert!(ui.hidden);
        ui.mouse_pressed(MouseButton::Middle);
        assert!(!ui.hidden && !ui.reveal_all);
        assert!(ui.frame().text.iter().any(|t| t.id.starts_with("dialogue")));
        assert_eq!(ui.director.snapshot(), before);
        assert_eq!(ui.engine.node().id, node);
        for view in [View::Pause, View::Settings, View::Title] {
            ui.perform(Action::Open(view));
            let before = ui.director.snapshot();
            let hidden = ui.hidden;
            ui.mouse_pressed(MouseButton::Middle);
            assert_eq!(ui.hidden, hidden);
            assert_eq!(ui.view, view);
            assert_eq!(ui.director.snapshot(), before);
        }
        std::fs::remove_dir_all(path).ok();
    }

    #[test]
    fn click_reveals_text_and_reports_actual_cg_voice_sources_and_blank_line() {
        let mut ui = ui();
        ui.enable_verbose_audio_diagnostics();
        ui.perform(Action::Jump("hill.00360".into()));
        ui.reveal_all = false;
        let mut output = Capture::default();
        let artwork = [
            PresentedArtwork {
                path: "assets/art/opening-v3/nagisa-a.png",
                variant: "4x",
            },
            PresentedArtwork {
                path: "assets/art/opening-v3/road.png",
                variant: "standard",
            },
        ];
        ui.mouse_released_into(MouseButton::Left, &artwork, &mut output);
        let text = String::from_utf8(output.bytes).unwrap();
        assert_eq!(ui.engine.node().id, "hill.00360");
        assert!(ui.reveal_all && output.flushed);
        assert_eq!(text.matches("[CLICK #").count(), 1);
        assert!(text.contains("shown_art=[opening-v3/nagisa-a.png:4x, opening-v3/road.png:standard]"));
        assert!(text.contains("cg=FGNG01A") && text.contains("assets/art/opening-v3/nagisa-a.png"));
        assert!(text.contains("seen0414.ss:") && text.contains("text_id=360"));
        assert!(text.contains("voice_id=041400020") && text.contains("assets/audio/voice-020.ogg"));
        assert!(text.contains("result=text_revealed"));
        assert!(text.contains("original=koe/z0414.ovk state=unavailable"));
        assert!(text.ends_with("\n\n") && !text.ends_with("\n\n\n"));
    }
    #[test]
    fn scene_wait_reports_live_event_rather_than_future_node_picture() {
        let mut ui = ui();
        ui.perform(Action::Start(false));
        let before = ui.director.snapshot();
        let mut output = Vec::new();
        ui.mouse_released_into(MouseButton::Middle, &[], &mut output);
        let text = String::from_utf8(output).unwrap();
        assert!(text.contains("event=scene source=seen6900.ss:13"));
        assert!(text.contains("asset=procedural:white") && text.contains("duration_ms=2000"));
        assert!(!text.contains("assets/art/opening-v3/snow.png"));
        assert_eq!(ui.director.snapshot(), before);
    }
    #[test]
    fn sky_reports_psc_bindings_and_both_mouse_buttons_log_once_without_frame_spam() {
        let mut ui = ui();
        ui.perform(Action::Jump("hill.sigh".into()));
        let before = ui.director.snapshot();
        let mut output = Vec::new();
        ui.mouse_released_into(MouseButton::Right, &[], &mut output);
        let text = String::from_utf8(output).unwrap();
        assert_eq!(ui.view, View::Pause);
        assert!(text.contains("resource=SPSCKEY00 binding=assets/art/opening-v3/sky.png"));
        assert!(text.contains("resource=SPSCKEY10 binding=assets/branding/key-presented.png"));
        assert!(text.contains("gan=SPSCKEY00") && !text.contains("BG080"));
        assert_eq!(ui.director.snapshot(), before);
        ui.update();
        assert_eq!(ui.diagnostics.sequence, 1);
        let mut output = Vec::new();
        ui.mouse_released_into(MouseButton::Right, &[], &mut output);
        assert_eq!(ui.view, View::Play);
        assert!(String::from_utf8(output).unwrap().starts_with("[CLICK #2]"));
    }
    #[test]
    fn new_shots_report_source_art_and_clear_the_previous_voice() {
        let mut ui = ui();
        ui.enable_verbose_audio_diagnostics();
        for (node, resource, asset) in [
            (
                "hill.breeze",
                "FGNG01E",
                "assets/art/opening-v4/nagisa-e.png",
            ),
            ("hill.uphill", "BG011", "assets/art/opening-v4/uphill.png"),
        ] {
            ui.perform(Action::Jump("hill.00640".into()));
            ui.perform(Action::Jump(node.into()));
            let mut output = Vec::new();
            ui.mouse_released_into(MouseButton::Middle, &[], &mut output);
            let text = String::from_utf8(output).unwrap();
            assert!(text.contains(&format!("render base resource={resource}")));
            assert!(text.contains(asset));
            assert!(text.contains("score_bgm=\"BGM02A\""));
            assert!(text.contains("audio voice=none"));
            assert!(text.ends_with("\n\n"));
        }
    }
    #[test]
    fn title_and_ignored_buttons_report_rendered_title_not_selected_story_background() {
        let mut ui = ui();
        let mut output = Vec::new();
        ui.mouse_released_into(MouseButton::Middle, &[], &mut output);
        let text = String::from_utf8(output).unwrap();
        assert!(
            text.contains("action=none")
                && text.contains("render title asset=assets/art/title-v1/grove.png cg=none")
        );
        let audio: Vec<_> = text
            .lines()
            .filter(|line| line.starts_with("  audio "))
            .collect();
        assert_eq!(audio, ["  audio device=unavailable"]);
        assert!(!text.contains("assets/art/opening-v3/snow.png"));
    }
    #[test]
    fn narration_does_not_report_a_stopped_previous_voice() {
        let mut ui = ui();
        ui.enable_verbose_audio_diagnostics();
        ui.perform(Action::Jump("hill.sigh".into()));
        ui.perform(Action::Jump("hill.girl".into()));
        let mut output = Vec::new();
        ui.mouse_released_into(MouseButton::Middle, &[], &mut output);
        let text = String::from_utf8(output).unwrap();
        assert!(text.contains("audio voice=none"));
        assert!(!text.contains("voice_id=041400000"));
    }
    #[test]
    fn missing_gan_is_reported_instead_of_silently_omitting_the_layer() {
        let mut ui = ui();
        ui.perform(Action::Jump("hill.sigh".into()));
        ui.animations.animations.remove("spsckey00");
        let mut output = Vec::new();
        ui.mouse_released_into(MouseButton::Middle, &[], &mut output);
        let text = String::from_utf8(output).unwrap();
        assert!(
            text.contains("resource=SPSCKEY00 gan=SPSCKEY00 set=0 status=missing_animation_or_set")
        );
    }
}

use midi_file::midly::MidiMessage;
use neothesia_core::render::{
    GlowRenderer, GuidelineRenderer, Image, ImageIdentifier, NoteLabels, QuadInstance,
    QuadRenderer, TextRenderer,
};
use std::time::{Duration, Instant};
use winit::{
    event::WindowEvent,
    keyboard::{Key, NamedKey},
};

use self::top_bar::{TopBar, TOP_BAR_HEIGHT};

use super::{NuonRenderer, Scene};
use crate::{
    NeothesiaEvent, context::Context, render::WaterfallRenderer, scene::MouseToMidiEventState,
    song::{Sections, Song}, utils::window::WinitEvent,
};

/// Ligne de trigger des notes au-dessus du haut du clavier (px logiques) ;
/// doit rester en phase avec le shader waterfall (`trigger_offset`).
const TRIGGER_OFFSET: f32 = 100.0;

/// Demi-largeur de la bande tactile de saisie de la ligne de split (px logiques).
/// Visuel inchangé (ligne 4 px) ; la zone de grip est plus large pour le doigt.
const SPLIT_HIT_HALF_WIDTH: f32 = 20.0;

/// Métronome : canal MIDI libre (ni 0 = morceau, ni 9 = crash) + timbre GM.
const METRO_CHANNEL: u8 = 15;
const METRO_PROGRAM: u8 = 115; // Woodblock
const METRO_KEY_STRONG: u8 = 84;
const METRO_KEY_WEAK: u8 = 72;

/// Position de la ligne de trigger (haut clavier - offset).
fn trigger_line_pos(
    keyboard_pos: &neothesia_core::utils::Point,
    offset: f32,
) -> neothesia_core::utils::Point {
    neothesia_core::utils::Point::new(keyboard_pos.x, keyboard_pos.y - offset)
}

/// Décalage de la zone de notes : 0 en mode jeu (trigger au clavier),
/// TRIGGER_OFFSET uniquement en mode assignation de mains.
impl PlayingScene {
    /// Édition = assignation de mains (seul mode qui décale la zone de trigger).
    /// Sections/loops ne déclenchent plus le décalage : ils se posent
    /// naturellement en navigation au doigt.
    pub fn is_edit_mode(&self) -> bool {
        self.top_bar.is_hands_separator_active()
    }

    pub fn current_trigger_offset(&self) -> f32 {
        if self.is_edit_mode() {
            TRIGGER_OFFSET
        } else {
            0.0
        }
    }

    /// Ligne de trigger courante selon le mode.
    pub fn trigger_line(&self) -> neothesia_core::utils::Point {
        trigger_line_pos(self.keyboard.pos(), self.current_trigger_offset())
    }
}
use neothesia_core::config::Hand;

mod keyboard;
pub use keyboard::Keyboard;

pub(crate) mod midi_player;
use midi_player::MidiPlayer;

mod rewind_controller;
use rewind_controller::RewindController;

mod toast_manager;
use toast_manager::ToastManager;

mod animation;
mod top_bar;
mod track_modes_overlay;

pub struct PlayingScene {
    keyboard: Keyboard,
    waterfall: WaterfallRenderer,
    guidelines: GuidelineRenderer,
    text_renderer: TextRenderer,
    nuon_renderer: NuonRenderer,
    metronome_icon: ImageIdentifier,
    logo_suppr: ImageIdentifier,

    note_labels: Option<NoteLabels>,

    player: MidiPlayer,
    /// Temps restant du silence entre deux tours de loop (player figé).
    loop_gap: std::time::Duration,
    rewind_controller: RewindController,
    quad_renderer_bg: QuadRenderer,
    quad_renderer_fg: QuadRenderer,
    glow: Option<GlowRenderer>,
    toast_manager: ToastManager,

    nuon: nuon::Ui,
    mouse_to_midi_state: MouseToMidiEventState,

    deduced_chord_name: String,

    top_bar: TopBar,
    /// Note (index in the sorted note list) hovered in hands mode.
    hands_mode_hover: Option<usize>,
    /// Split (index in hand_splits) whose cutoff line is being dragged.
    hands_mode_drag_split: Option<usize>,
    /// Hands mode: last cursor y of the vertical navigation drag (neutral zone).
    hands_mode_nav: Option<f32>,
    /// Hands mode: cursor y at drag start (neutral zone); distance from the
    /// release y decides if the gesture is a tap (<= 10 px) or a drag.
    hands_mode_nav_start_y: Option<f32>,
    /// Hands mode: (instant, moved?) of the last LMB release on a neutral
    /// zone, used to detect a double-click validation within 350 ms.
    hands_mode_last_release: Option<(Instant, bool)>,
    /// Play mode: last cursor y of the vertical navigation drag (above keys).
    nav_last_y: Option<f32>,
    /// Scrub blips still sounding: (note index, remaining duration). Expired in
    /// `update()` by `delta` (no timer in the sound layer).
    scrub_active: Vec<(usize, Duration)>,
    /// Loop sections (multiple, coexisting). Created via the green overlay button.
    sections: Sections,
    /// Metronome click level: 0 (off), 33, 66, 100.
    metronome_level: u8,
    /// Time (s, without lead-in) of the next metronome tick.
    metronome_next_tick: f64,
    /// Le prochain battement est-il un temps fort ?
    metronome_next_strong: bool,
    /// Dernier `time_without_lead_in` vu (détection des sauts).
    metronome_last_now: f64,
    /// Metronome clicks still sounding: (key, remaining duration).
    metronome_sounding: Vec<(u8, Duration)>,
}

impl PlayingScene {
    pub fn new(ctx: &mut Context, song: Song) -> Self {
        let keyboard = Keyboard::new(ctx, song.config.clone());

        let keyboard_layout = keyboard.layout();

        let guidelines = GuidelineRenderer::new(
            keyboard_layout.clone(),
            trigger_line_pos(keyboard.pos(), 0.0),
            ctx.config.vertical_guidelines(),
            ctx.config.horizontal_guidelines(),
            song.file.measures.clone(),
        );

        let hidden_tracks: Vec<usize> = song
            .config
            .tracks
            .iter()
            .filter(|t| !t.visible)
            .map(|t| t.track_id)
            .collect();

        let mut waterfall = WaterfallRenderer::new(
            &ctx.gpu,
            &song.file.tracks,
            &hidden_tracks,
            &ctx.config,
            &ctx.transform,
            keyboard_layout.clone(),
        );

        let text_renderer = ctx.text_renderer_factory.new_renderer();

        let label_pos = trigger_line_pos(keyboard.pos(), 0.0);
        let note_labels = ctx.config.note_labels().then_some(NoteLabels::new(
            label_pos,
            waterfall.notes(),
            ctx.text_renderer_factory.new_renderer(),
        ));

        let player = MidiPlayer::new(
            ctx.output_manager.connection().clone(),
            song,
            keyboard_layout.range.clone(),
            ctx.config.separate_channels(),
        );
        waterfall.update(player.time_without_lead_in());
        waterfall
            .pipeline()
            .set_trigger_offset(&ctx.gpu.queue, 0.0);

        let quad_renderer_bg = ctx.quad_renderer_factory.new_renderer();
        let quad_renderer_fg = ctx.quad_renderer_factory.new_renderer();

        let glow = ctx.config.glow().then_some(GlowRenderer::new(
            &ctx.gpu,
            &ctx.transform,
            keyboard.layout(),
        ));

        let sections = Self::load_song_sections(&player);

        let mut nuon_renderer = NuonRenderer::new(ctx);
        let metronome_icon = nuon_renderer.add_image(Image::new(
            &ctx.gpu.device,
            &ctx.gpu.queue,
            bytes::Bytes::from_static(include_bytes!("../../../../assets/Metro.png")),
        ));
        let logo_suppr = nuon_renderer.add_image(Image::new(
            &ctx.gpu.device,
            &ctx.gpu.queue,
            bytes::Bytes::from_static(include_bytes!("../../../../assets/Logo_Suppr.png")),
        ));

        Self {
            keyboard,
            guidelines,
            note_labels,
            text_renderer,
            nuon_renderer,

            waterfall,
            player,
            loop_gap: std::time::Duration::ZERO,
            rewind_controller: RewindController::new(),
            quad_renderer_bg,
            quad_renderer_fg,
            glow,
            toast_manager: ToastManager::default(),

            metronome_icon,
            logo_suppr,
            nuon: nuon::Ui::new(),
            mouse_to_midi_state: MouseToMidiEventState::default(),
            deduced_chord_name: String::new(),

            top_bar: TopBar::new(),
            hands_mode_hover: None,
            hands_mode_drag_split: None,
            hands_mode_nav: None,
            hands_mode_nav_start_y: None,
            hands_mode_last_release: None,
            nav_last_y: None,
            scrub_active: Vec::new(),
            sections,
            metronome_level: 0,
            metronome_next_tick: 0.0,
            metronome_next_strong: true,
            metronome_last_now: 0.0,
            metronome_sounding: Vec::new(),
        }
    }

    /// Sections persistées dans le sidecar JSON de la chanson
    /// (`<stem>.neothesia.json`), si présent ; sinon liste vide.
    fn load_song_sections(player: &MidiPlayer) -> Sections {
        let Some(path) = player.song().file.path.as_ref() else {
            return Sections::default();
        };
        crate::sections_io::load_sections(path)
            .into_iter()
            .fold(Sections::default(), |mut sections, sec| {
                sections.add(sec.start, sec.end);
                sections
            })
    }

    fn update_glow(&mut self, delta: Duration) {
        let Some(glow) = &mut self.glow else {
            return;
        };

        glow.clear();

        let keys = &self.keyboard.layout().keys;
        let states = self.keyboard.key_states();

        for (key, state) in keys.iter().zip(states) {
            let Some(color) = state.pressed_by_file() else {
                continue;
            };

            glow.push(
                key.id(),
                *color,
                key.x(),
                self.keyboard.pos().y,
                key.width(),
                delta,
            );
        }
    }

    fn update_chord_identifier(&mut self, enabled: bool) {
        if !enabled {
            return;
        }

        let start = self.keyboard.layout().range.start();
        let notes = self
            .keyboard
            .key_states()
            .iter()
            .enumerate()
            .filter(|(_, state)| state.pressed_by_user().is_some())
            .map(|(id, _)| id as u8 + start)
            .collect::<Vec<_>>();

        self.deduced_chord_name = super::freeplay::chords::deduce_name(&notes).unwrap_or_default();
    }

    #[profiling::function]
    fn update_midi_player(&mut self, ctx: &Context, delta: Duration) -> f32 {
        // Silence entre deux tours de loop : le player est figé (pas d'avance,
        // pas de son) jusqu'à l'expiration du gap.
        if self.loop_gap > Duration::ZERO {
            self.loop_gap = self.loop_gap.saturating_sub(delta);
            return self.player.time_without_lead_in() + ctx.config.animation_offset();
        }

        if self.top_bar.loop_active() {
            if let Some(section) = self.top_bar.loop_section() {
                // Sections stockées en temps musical (sans lead-in) ; set_time/time
                // utilisent le référentiel absolu (lead-in inclus).
                let lead_in = self.player.lead_in();
                if self.player.time() >= section.end + lead_in {
                    // Petit pré-roulement (250 ms) avant le début de section :
                    // la note posée pile sur `section.start` serait déclenchée
                    // au même instant que le saut et ne sonnerait pas.
                    let pre_roll = Duration::from_millis(250);
                    let start = section.start.checked_sub(pre_roll).unwrap_or_default();
                    self.player.set_time(start + lead_in);
                    self.keyboard.reset_notes();
                    // 2 s de silence entre la fin et la reprise de la section.
                    self.loop_gap = Duration::from_secs(2);
                }
            }
        }

        if self.player.play_along().are_required_keys_pressed() {
            let delta = (delta / 10) * (ctx.config.speed_multiplier() * 10.0) as u32;
            let midi_events = self.player.update(delta);
            self.keyboard.file_midi_events(&ctx.config, &midi_events);
        }

        self.player.time_without_lead_in() + ctx.config.animation_offset()
    }

    #[profiling::function]
    fn resize(&mut self, ctx: &mut Context) {
        self.keyboard.resize(ctx);

        self.guidelines.set_layout(self.keyboard.layout().clone());
        self.apply_trigger_layout(ctx);

        self.apply_hands_separator(ctx);
    }

    /// Mode-aware trigger layout: shader offset + guideline/label positions
    /// follow the trigger line (0 px en mode jeu, TRIGGER_OFFSET en mode
    /// édition). Called each frame and on resize.
    pub fn apply_trigger_layout(&mut self, ctx: &mut Context) {
        let offset = self.current_trigger_offset();
        let pos = trigger_line_pos(self.keyboard.pos(), offset);
        self.waterfall
            .pipeline()
            .set_trigger_offset(&ctx.gpu.queue, offset);
        self.guidelines.set_pos(pos);
        if let Some(note_labels) = self.note_labels.as_mut() {
            note_labels.set_pos(pos);
        }
    }

    /// Re-applies the hand mapping to the waterfall and the keyboard.
    /// The hands come from `SongConfig::effective_hands` (single source of truth).
    pub fn apply_hands_separator(&mut self, ctx: &mut Context) {
        let song = self.player.song();
        let notes = self.waterfall.notes().as_slice();
        let hands = song.config.effective_hands(notes);
        let lookup = song.config.hand_lookup(notes);

        self.waterfall.set_hand_mapping(
            &ctx.config,
            self.keyboard.layout().clone(),
            Some(&hands),
        );
        self.keyboard.set_song_config(song.config.clone());
        self.keyboard.set_hand_lookup(lookup);
    }

    /// Persists the hand changes into the MIDI file: right hand → first
    /// musical track, left hand → second, unassigned notes on a fresh track.
    /// Returns true when the file was written.
    fn commit_hands_to_file(&self) -> bool {
        let song = self.player.song();
        if song.config.hand_overrides.is_empty() && song.config.hand_splits.is_empty() {
            log::info!("[hands] aucune modification de main, sauvegarde ignorée");
            return false;
        }
        let Some(src) = song.file.path.as_ref() else {
            log::warn!("[hands] sauvegarde impossible: aucun chemin source");
            return false;
        };

        // Hand per NoteList index, grouped by note identity so the midi-file
        // crate can match the notes it rebuilds from the source file.
        let mut pending: std::collections::HashMap<
            (usize, Duration, Duration, u8, u8, u8),
            std::collections::VecDeque<Hand>,
        > = std::collections::HashMap::new();
        for (idx, note) in self.waterfall.notes().iter().enumerate() {
            let hand = song.config.effective_hand(idx, note);
            pending
                .entry((
                    note.track_id,
                    note.start,
                    note.end,
                    note.note,
                    note.velocity,
                    note.channel,
                ))
                .or_default()
                .push_back(hand);
        }

        let total_notes = pending.values().map(std::collections::VecDeque::len).sum::<usize>();

        // Destination tracks follow the source's *musical* tracks (those
        // holding notes), in file order: first = right hand, second = left
        // hand. A source without a left hand track gets one created just
        // past its last track (single-musical-track files keep their melody
        // on its own track, rendered as the right hand). Unassigned notes
        // (Both) always land on a fresh track so they reload as unassigned.
        let musical = song.file.musical_track_ids();
        let max_track = musical.iter().copied().max().unwrap_or(0);
        let right_track = musical.first().copied().unwrap_or(0);
        let left_track = musical.get(1).copied().unwrap_or(max_track + 1);
        let unassigned_track = if musical.len() >= 2 { max_track + 1 } else { max_track + 2 };

        let mut target = |note: &midi_file::MidiNote| -> Option<usize> {
            let key = (
                note.track_id,
                note.start,
                note.end,
                note.note,
                note.velocity,
                note.channel,
            );
            let Some(queue) = pending.get_mut(&key) else {
                return None;
            };
            let Some(hand) = queue.pop_front() else {
                return None;
            };
            Some(match hand {
                Hand::Right => right_track,
                Hand::Left => left_track,
                Hand::Both => unassigned_track,
            })
        };

        match song.file.save_hands(src, &mut target) {
            Ok(()) => {
                log::info!("[hands] sauvegarde OK : {:?} ({total_notes} notes)", src);
                true
            }
            Err(e) => {
                log::error!("[hands] erreur de sauvegarde: {e}");
                false
            }
        }
    }

    /// « Continuer » (hands mode): persists the hand changes, then reloads
    /// the saved file from disk and restarts the playing scene
    /// (NeothesiaEvent::Play), so keyboard and waterfall reflect the saved
    /// file and the hand edits (splits + overrides) are cleared.
    fn save_hands(&self, ctx: &Context) {
        let Some(src) = self.player.song().file.path.as_ref() else {
            return;
        };
        if !self.commit_hands_to_file() {
            return;
        }
        match midi_file::MidiFile::new(src).map(Song::new) {
            Ok(reloaded) => {
                log::info!("[hands] rechargement du fichier OK, scène relancée");
                ctx.proxy
                    .send_event(NeothesiaEvent::Play(reloaded))
                    .ok();
            }
            Err(e) => log::error!("[hands] rechargement impossible: {e}"),
        }
    }

    /// Hands mode: double-click on a neutral zone validates the hand
    /// assignment of the following notes — the MIDI file is written and the
    /// song is reloaded in-place (waterfall + keyboard updated), so the
    /// overlay stays open with the new hand mapping visible.
    fn validate_hands(&mut self, ctx: &mut Context) {
        if !self.commit_hands_to_file() {
            return;
        }
        let Some(src) = self.player.song().file.path.clone() else {
            log::warn!("[hands] rechargement impossible: aucun chemin source");
            return;
        };
        match midi_file::MidiFile::new(&src).map(Song::new) {
            Ok(reloaded) => {
                self.player.replace_song(reloaded);

                // Rebuild waterfall with the new tracks.
                let hidden_tracks: Vec<usize> = self
                    .player
                    .song()
                    .config
                    .tracks
                    .iter()
                    .filter(|t| !t.visible)
                    .map(|t| t.track_id)
                    .collect();
                self.waterfall = WaterfallRenderer::new(
                    &ctx.gpu,
                    &self.player.song().file.tracks,
                    &hidden_tracks,
                    &ctx.config,
                    &ctx.transform,
                    self.keyboard.layout().clone(),
                );
                self.waterfall.update(self.player.time_without_lead_in());
                let offset = self.current_trigger_offset();
                self.waterfall
                    .pipeline()
                    .set_trigger_offset(&ctx.gpu.queue, offset);

                // Rebuild guidelines.
                self.guidelines = GuidelineRenderer::new(
                    self.keyboard.layout().clone(),
                    trigger_line_pos(self.keyboard.pos(), offset),
                    ctx.config.vertical_guidelines(),
                    ctx.config.horizontal_guidelines(),
                    self.player.song().file.measures.clone(),
                );

                // Rebuild note labels.
                self.note_labels = ctx.config.note_labels().then_some(NoteLabels::new(
                    trigger_line_pos(self.keyboard.pos(), offset),
                    self.waterfall.notes(),
                    ctx.text_renderer_factory.new_renderer(),
                ));

                // Re-apply hands separator (colors from track assignments).
                self.apply_hands_separator(ctx);

                // Reset navigation state.
                self.hands_mode_nav = None;
                self.hands_mode_nav_start_y = None;
                self.hands_mode_last_release = None;

                log::info!("[hands] assignation validée, chanson rechargée en place");
            }
            Err(e) => log::error!("[hands] rechargement impossible: {e}"),
        }
    }

    /// Shared time → screen-y conversion (SPEC §4), used by both the note
    /// rect and the split zone rendering (no formula duplication).
    fn time_to_y(win_h: f32, speed: f32, time: f32, t: Duration, offset: f32) -> f32 {
        win_h - win_h / 5.0 - offset - (t.as_secs_f32() - time) * speed.abs()
    }

    /// Screen rect (logical units) of a note in the waterfall, if visible.
    fn hands_mode_note_rect(
        this: &PlayingScene,
        ctx: &Context,
        idx: usize,
    ) -> Option<(f32, f32, f32, f32)> {
        let note = this.waterfall.notes().get(idx)?;
        let layout = this.keyboard.layout();
        if !layout.range.contains(note.note) || note.channel == 9 {
            return None;
        }

        let key = &layout.keys[note.note as usize - layout.range.start() as usize];
        let win_h = ctx.window_state.logical_size.height;
        let speed = ctx.config.animation_speed() / ctx.window_state.scale_factor as f32;
        let h = note.duration.as_secs_f32().max(0.1) * speed.abs();
        let time = this.player.time_without_lead_in() + ctx.config.animation_offset();
        let y_top = Self::time_to_y(
            win_h,
            speed,
            time,
            note.start,
            this.current_trigger_offset(),
        ) - if speed > 0.0 {
            h
        } else {
            0.0
        };

        Some((key.x(), y_top, key.width(), h))
    }

    /// Hands mode only: for each split, draws the zone from the split start
    /// up to the next split (or the top of the screen), tinted Left (blue,
    /// left of the cutoff) / Right (violet, right), plus a 2px vertical line
    /// on the cutoff (SPEC §4).
    fn draw_hand_split_zones(&mut self, ctx: &Context) {
        let splits = &self.player.song().config.hand_splits;
        if splits.is_empty() {
            return;
        }

        let layout = self.keyboard.layout();
        let win_w = ctx.window_state.logical_size.width;
        let win_h = ctx.window_state.logical_size.height;
        let speed = ctx.config.animation_speed() / ctx.window_state.scale_factor as f32;
        let time = self.player.time_without_lead_in() + ctx.config.animation_offset();

        let left = Hand::Left.color().base;
        let right = Hand::Right.color().base;

        for (i, split) in splits.iter().enumerate() {
            if !layout.range.contains(split.pitch) {
                continue;
            }
            let cutoff = &layout.keys[split.pitch as usize - layout.range.start() as usize];
            let line_x = cutoff.x();

            let y_bottom =
                Self::time_to_y(win_h, speed, time, split.start, self.current_trigger_offset());
            let y_top = splits
                .get(i + 1)
                .map(|next| {
                    Self::time_to_y(win_h, speed, time, next.start, self.current_trigger_offset())
                })
                .unwrap_or(0.0)
                .min(y_bottom);
            if y_top >= y_bottom {
                continue;
            }
            let zone_h = y_bottom - y_top;

            self.quad_renderer_bg.push(QuadInstance {
                position: [0.0, y_top],
                size: [line_x, zone_h],
                color: [left.0 as f32 / 255.0, left.1 as f32 / 255.0, left.2 as f32 / 255.0, 0.25],
                ..Default::default()
            });
            self.quad_renderer_bg.push(QuadInstance {
                position: [line_x, y_top],
                size: [win_w - line_x, zone_h],
                color: [right.0 as f32 / 255.0, right.1 as f32 / 255.0, right.2 as f32 / 255.0, 0.25],
                ..Default::default()
            });
            self.quad_renderer_bg.push(QuadInstance {
                position: [line_x, y_top],
                size: [2.0, zone_h],
                color: [1.0, 1.0, 1.0, 0.9],
                ..Default::default()
            });
        }
    }

    /// Draws each loop section as a full-width frame (very light fill + thin
    /// outline) spanning its [start, end] range, clipped to the waterfall band.
    /// Orange / green alternated per section, low opacity (SPEC §sections).
    fn draw_sections(&mut self, ctx: &Context) {
        let sections = self.sections.as_slice();
        let pending = self.top_bar.section_pending_start;
        if sections.is_empty() && pending.is_none() {
            return;
        }

        let win_w = ctx.window_state.logical_size.width;
        let win_h = ctx.window_state.logical_size.height;
        let speed = ctx.config.animation_speed() / ctx.window_state.scale_factor as f32;
        let time = self.player.time_without_lead_in() + ctx.config.animation_offset();
        let keyboard_top = win_h - win_h / 5.0;

        let orange: [f32; 3] = [1.0, 0.647, 0.0];
        let green: [f32; 3] = [0.30, 0.80, 0.30];

        for (i, section) in sections.iter().enumerate() {
            let rgb = if i % 2 == 0 { orange } else { green };
            let y_bottom = Self::time_to_y(
                win_h,
                speed,
                time,
                section.start,
                self.current_trigger_offset(),
            )
            .min(keyboard_top);
            let y_top = Self::time_to_y(win_h, speed, time, section.end, self.current_trigger_offset())
                .max(0.0);
            if y_top >= y_bottom {
                continue;
            }
            let h = y_bottom - y_top;

            self.quad_renderer_bg.push(QuadInstance {
                position: [0.0, y_top],
                size: [win_w, h],
                color: [rgb[0], rgb[1], rgb[2], 0.019],
                border_color: [rgb[0], rgb[1], rgb[2], 0.188],
                border_width: 1.5,
                ..Default::default()
            });
        }

        // Borne de début en attente : ligne jaune traversant la waterfall.
        if let Some(p) = pending {
            let y = Self::time_to_y(win_h, speed, time, p, self.current_trigger_offset())
                .clamp(0.0, keyboard_top);
            self.quad_renderer_bg.push(QuadInstance {
                position: [0.0, y - 2.0],
                size: [win_w, 4.0],
                color: [1.0, 0.84, 0.0, 0.9],
                ..Default::default()
            });
        }
    }

    /// Chords déduits par mesure (SPEC §chords) : label à gauche sur la 1ʳᵉ
    /// ligne de chaque span visible + accord courant en grand au-dessus du
    /// clavier (réutilisation du nommage `chords::ChordSpan`).
    fn draw_deduced_chords(&mut self, ctx: &Context) {
        let chords = self.player.song().chords.as_slice();
        if chords.is_empty() {
            return;
        }

        let win_w = ctx.window_state.logical_size.width;
        let win_h = ctx.window_state.logical_size.height;
        let speed = ctx.config.animation_speed() / ctx.window_state.scale_factor as f32;
        let time = self.player.time_without_lead_in() + ctx.config.animation_offset();
        let keyboard_top = win_h - win_h / 5.0;
        let now = self.player.time_without_lead_in();
        let current = chords
            .iter()
            .find(|s| now >= s.start.as_secs_f32() && now < s.end.as_secs_f32());

        for span in chords {
            let y_bottom = Self::time_to_y(
                win_h,
                speed,
                time,
                span.start,
                self.current_trigger_offset(),
            );
            let y_top = Self::time_to_y(win_h, speed, time, span.end, self.current_trigger_offset());
            if y_bottom <= 0.0 || y_top >= keyboard_top {
                continue;
            }
            let is_current = Some(span) == current;
            nuon::label()
                .text(span.name.clone())
                .font_size(if is_current { 24.0 } else { 17.0 })
                .bold(is_current)
                .x(10.0)
                .y(y_top.max(0.0))
                .width(110.0)
                .height(22.0)
                .text_justify(nuon::TextAlign::Start)
                .build(&mut self.nuon);
        }

        if let Some(span) = current {
            nuon::label()
                .text(span.name.clone())
                .font_size(34.0)
                .bold(true)
                .y(keyboard_top - 78.0)
                .height(34.0)
                .width(win_w)
                .build(&mut self.nuon);
        }
    }

    /// In hands mode: the split whose cutoff line is under the cursor
    /// (within SPLIT_HIT_HALF_WIDTH) and inside its zone, as (index, line x) (SPEC §5).
    fn split_line_at(
        this: &PlayingScene,
        ctx: &Context,
        x: f32,
        y: f32,
    ) -> Option<(usize, f32)> {
        let layout = this.keyboard.layout();
        let splits = &this.player.song().config.hand_splits;
        let win_h = ctx.window_state.logical_size.height;
        let speed = ctx.config.animation_speed() / ctx.window_state.scale_factor as f32;
        let time = this.player.time_without_lead_in() + ctx.config.animation_offset();

        for (i, split) in splits.iter().enumerate() {
            if !layout.range.contains(split.pitch) {
                continue;
            }
            let line_x = layout.keys[split.pitch as usize - layout.range.start() as usize].x();
            if (x - line_x).abs() > SPLIT_HIT_HALF_WIDTH {
                continue;
            }
            let y_bottom =
                Self::time_to_y(win_h, speed, time, split.start, this.current_trigger_offset());
            let y_top = splits
                .get(i + 1)
                .map(|next| {
                    Self::time_to_y(win_h, speed, time, next.start, this.current_trigger_offset())
                })
                .unwrap_or(0.0)
                .min(y_bottom);
            if y >= y_top && y <= y_bottom {
                return Some((i, line_x));
            }
        }
        None
    }

    /// Hands mode: vertical drag on a neutral zone = navigation (drag down =
    /// forward, drag up = backward). 1 logical px = 1/|speed| second, same
    /// px/s as `time_to_y` (shared formula).
    fn vertical_scrub(this: &mut PlayingScene, ctx: &Context, last_y: f32, new_y: f32) {
    let speed = ctx.config.animation_speed().abs().max(1.0);
    // Position musicale (sans lead-in) : c'est la position visuelle de la tête
    // de lecture (frise → clavier) et le référentiel de `note.start`.
    let from_song = Duration::from_secs_f32(this.player.time_without_lead_in().max(0.0));
    // Référentiel ABSOLU pour set_time() et length().
    let from_t = this.player.time();
    let raw_t = from_t.as_secs_f32() + (new_y - last_y) / speed;
    let len = this.player.length().as_secs_f32();
    let to_t = Duration::from_secs_f32(raw_t.clamp(0.0, len));
    // Reposition WITHOUT stop_all() so the scrub blips are not cut off on
    // every mouse move (legato/expiry handle their own NoteOffs).
    this.player.set_time_quiet(to_t);
    this.keyboard.reset_notes();
    let to_song = Duration::from_secs_f32(this.player.time_without_lead_in().max(0.0));
    Self::scrub_sound(this, from_song, to_song);
    }

    /// Prochain battement (temps en s sans lead-in, est_temps_fort) dont le temps
    /// est >= t, calé sur les mesures du fichier (mêmes lignes que le waterfall).
    fn next_beat_after(&self, t: f64) -> (f64, bool) {
        let file = &self.player.song().file;
        let n = file.time_signature.0.max(1) as f64;
        let ms = &file.measures;
        if ms.len() >= 2 {
            let i = ms
                .partition_point(|m| m.as_secs_f64() <= t)
                .saturating_sub(1)
                .min(ms.len() - 2);
            let start = ms[i].as_secs_f64();
            let len = ms[i + 1].as_secs_f64() - start;
            if len > 0.0 {
                let beat_len = len / n;
                let k = ((t - start) / beat_len).ceil().max(0.0);
                return (start + k * beat_len, k % n == 0.0);
            }
        }
        // Repli : grille régulière depuis 0 au BPM courant.
        let bpm = file
            .tempo_track
            .bpm_at(Duration::from_secs_f64(t.max(0.0)))
            .max(0.1);
        let beat_len = 60.0 / bpm;
        let k = (t / beat_len).ceil().max(0.0);
        (k * beat_len, k % n == 0.0)
    }

    /// Metronome click sur un canal LIBRE (METRO_CHANNEL, timbre woodblock) :
    /// fort sur le temps fort, faible sur les autres, calé sur les mesures du
    /// fichier. `time_without_lead_in()` est déjà en temps du morceau : pas de
    /// multiplication par la vitesse. Silencieux en pause.
    /// NB : jamais le canal 9 (crash silencieux) ni le canal 0 (celui du morceau).
    fn update_metronome(&mut self, delta: Duration) {
        // Expire les clicks en cours (pas de timer dans la couche son).
        if !self.metronome_sounding.is_empty() {
            let mut keep = Vec::new();
            for (key, remaining) in std::mem::take(&mut self.metronome_sounding) {
                if remaining > delta {
                    keep.push((key, remaining - delta));
                } else {
                    self.player.stop_note(METRO_CHANNEL, key);
                }
            }
            self.metronome_sounding = keep;
        }

        let level = self.metronome_level;
        if level == 0 || self.player.is_paused() {
            return;
        }

        let now = self.player.time_without_lead_in() as f64;

        // Saut (scrub, boucle, rewind, reprise) : on se recale, sans rafale.
        if now < self.metronome_last_now || now - self.metronome_last_now > 0.5 {
            let (t, strong) = self.next_beat_after(now);
            self.metronome_next_tick = t;
            self.metronome_next_strong = strong;
        }
        self.metronome_last_now = now;

        while self.metronome_next_tick <= now {
            let strong = self.metronome_next_strong;
            let key = if strong { METRO_KEY_STRONG } else { METRO_KEY_WEAK };
            let vel = if strong { level } else { (level * 2 / 3).max(10) };

            // Legato : couper le click précédent.
            for (k, _) in std::mem::take(&mut self.metronome_sounding) {
                self.player.stop_note(METRO_CHANNEL, k);
            }
            self.player.play_note(METRO_CHANNEL, key, vel);
            self.metronome_sounding.push((key, Duration::from_millis(100)));

            let (t, s) = self.next_beat_after(self.metronome_next_tick + 0.001);
            self.metronome_next_tick = t;
            self.metronome_next_strong = s;
        }
    }

    /// Cycle le niveau du métronome 0 → 33 → 66 → 100 → 0.
    pub fn cycle_metronome(&mut self) {
        self.metronome_level = match self.metronome_level {
            0 => 33,
            33 => 66,
            66 => 100,
            _ => 0,
        };
        if self.metronome_level == 33 {
            // Timbre percussif sur le canal dédié (une fois à l'activation).
            self.player.set_program(METRO_CHANNEL, METRO_PROGRAM);
        }
        if self.metronome_level > 0 {
            let now = self.player.time_without_lead_in() as f64;
            let (t, strong) = self.next_beat_after(now);
            self.metronome_next_tick = t;
            self.metronome_next_strong = strong;
            self.metronome_last_now = now;
        } else {
            for (k, _) in std::mem::take(&mut self.metronome_sounding) {
                self.player.stop_note(METRO_CHANNEL, k);
            }
        }
    }

    pub fn metronome_level(&self) -> u8 {
        self.metronome_level
    }

    /// Expire scrub blips whose remaining time has elapsed (advance by `delta`
    /// — the sound layer has no timer).
    fn expire_scrub_blips(&mut self, delta: Duration) {
        if self.scrub_active.is_empty() {
            return;
        }
        let notes = self.waterfall.notes();
        let mut keep = Vec::new();
        for (idx, remaining) in std::mem::take(&mut self.scrub_active) {
            if remaining > delta {
                keep.push((idx, remaining - delta));
            } else if let Some(note) = notes.get(idx) {
                self.player.stop_note(0, note.note as u8);
            }
        }
        self.scrub_active = keep;
    }

    /// Scrub sound (shared by play and hands mode): play a short blip for each
    /// note whose start is crossed between `from_t` and `to_t` (absolute).
    /// Same sound as a keyboard key trigger: channel 0, velocity 100, and only
    /// notes inside the keyboard range.
    fn scrub_sound(this: &mut PlayingScene, from_t: Duration, to_t: Duration) {
        let (lo, hi) = if from_t <= to_t { (from_t, to_t) } else { (to_t, from_t) };
        if lo == hi {
            return;
        }
        let range = this.keyboard.range().clone();
        let notes = this.waterfall.notes();
        let crossed: Vec<usize> = notes
            .iter()
            .enumerate()
            .filter(|(_, n)| n.start >= lo && n.start < hi && range.contains(n.note))
            .map(|(i, _)| i)
            .collect();
        if crossed.is_empty() {
            return;
        }
        // Legato : on coupe les blips en cours quand les suivants arrivent.
        for (idx, _) in std::mem::take(&mut this.scrub_active) {
            if let Some(note) = notes.get(idx) {
                this.player.stop_note(0, note.note as u8);
            }
        }
        // Correct timbre for this position (before the NoteOns). `load_programs`
        // expects the absolute (lead-in-inclusive) playback time.
        this.player.load_programs(hi + this.player.lead_in());
        let blip = Duration::from_millis(1500);
        for idx in crossed {
            let Some(note) = notes.get(idx) else {
                continue;
            };
            this.scrub_active.push((idx, blip));
            // Navigation : volume réduit (velocity 100 → 50).
            this.player.play_note(0, note.note as u8, 50);
        }
    }

    /// In hands mode: MIDI pitch of the key under the cursor (drag snapping, SPEC §5).
    /// `Key::note_id` is octave-relative (0–11), but the layout's keys are laid
    /// out in ascending pitch order starting at the range's first pitch, so the
    /// key index is exactly the offset from `range.start()`.
    fn pitch_at_cursor(this: &PlayingScene, x: f32) -> u8 {
        let layout = this.keyboard.layout();
        let idx = layout.keys.iter().rposition(|k| x >= k.x()).unwrap_or(0);
        let pitch = layout.range.start() as u16 + idx as u16;
        pitch.min(u8::MAX as u16) as u8
    }

    /// In hands mode: finds the hovered note and highlights it.
    fn update_hands_mode_hover(&mut self, ctx: &Context) {
        if !self.top_bar.is_hands_separator_active() {
            self.hands_mode_hover = None;
            return;
        }

        let cursor = ctx.window_state.cursor_logical_position;
        let mut hovered: Option<(usize, f32)> = None;

        for (idx, _) in self.waterfall.notes().iter().enumerate() {
            let Some((x, y, w, h)) = Self::hands_mode_note_rect(self, ctx, idx) else {
                continue;
            };
            if cursor.x >= x && cursor.x <= x + w && cursor.y >= y && cursor.y <= y + h {
                let area = w * h;
                if hovered.is_none() || area < hovered.unwrap().1 {
                    hovered = Some((idx, area));
                }
            }
        }

        let hovered_idx = hovered.map(|(idx, _)| idx);

        if hovered_idx != self.hands_mode_hover {
            log::info!("[hands] hover: {:?}", hovered_idx);
        }

        if let Some(idx) = hovered_idx {
            if let Some((x, y, w, h)) = Self::hands_mode_note_rect(self, ctx, idx) {
                self.quad_renderer_fg.push(QuadInstance {
                    position: [x, y],
                    size: [w, h],
                    color: [1.0, 1.0, 1.0, 0.4],
                    ..Default::default()
                });
            }
        }

        self.hands_mode_hover = hovered_idx;
    }
}

impl Scene for PlayingScene {
    #[profiling::function]
    fn update(&mut self, ctx: &mut Context, delta: Duration) {
        self.quad_renderer_bg.clear();
        self.quad_renderer_fg.clear();

        self.rewind_controller.update(&mut self.player, ctx, delta);
        self.toast_manager.update(&mut self.text_renderer);

        let time = self.update_midi_player(ctx, delta);
        self.expire_scrub_blips(delta);
        self.update_metronome(delta);
        self.apply_trigger_layout(ctx);
        self.waterfall.update(time);
        self.guidelines.update(
            &mut self.quad_renderer_bg,
            ctx.config.animation_speed(),
            ctx.window_state.scale_factor as f32,
            time,
            ctx.window_state.logical_size,
        );
        self.keyboard
            .update(&mut self.quad_renderer_fg, &mut self.text_renderer);

        // Seconde barre de trigger : mode édition uniquement (assignation de
        // mains / loop). En mode jeu, le trigger reste le trait rouge au
        // contact du clavier.
        if self.top_bar.is_hands_separator_active() {
            let trigger = self.trigger_line();
            self.quad_renderer_bg.push(QuadInstance {
                position: [self.keyboard.pos().x, trigger.y - 2.0],
                size: [self.keyboard.layout().width, 4.0],
                color: [0.25, 0.02, 0.02, 1.0],
                ..Default::default()
            });
        }

        if self.top_bar.is_hands_separator_active() {
            self.draw_hand_split_zones(ctx);
        }
        if !self.sections.is_empty() || self.top_bar.section_pending_start.is_some() {
            self.draw_sections(ctx);
        }
        self.update_hands_mode_hover(ctx);
        self.update_chord_identifier(ctx.config.chord_identifier());
        if let Some(note_labels) = self.note_labels.as_mut() {
            note_labels.update(
                ctx.window_state.physical_size,
                ctx.window_state.scale_factor as f32,
                self.keyboard.renderer(),
                ctx.config.animation_speed(),
                time,
            );
        }

        self.update_glow(delta);

        TopBar::update(self, ctx);

        track_modes_overlay::overlay(self, ctx);

        if ctx.config.chord_identifier() {
            nuon::label()
                .text(&self.deduced_chord_name)
                .font_size(25.0)
                .y(self.keyboard.pos().y - 35.0)
                .height(25.0)
                .width(ctx.window_state.logical_size.width)
                .build(&mut self.nuon);
        }

        if ctx.config.deduced_chords() {
            self.draw_deduced_chords(ctx);
        }

        super::render_nuon(&mut self.nuon, &mut self.nuon_renderer, ctx);

        self.quad_renderer_bg.prepare();
        self.quad_renderer_fg.prepare();

        if let Some(glow) = &mut self.glow {
            glow.prepare();
        }

        #[cfg(debug_assertions)]
        self.text_renderer.queue_fps(
            ctx.fps_ticker.avg(),
            self.top_bar
                .topbar_expand_animation
                .animate_bool(5.0, 80.0, ctx.frame_timestamp),
        );
        self.text_renderer.update(
            ctx.window_state.physical_size,
            ctx.window_state.scale_factor as f32,
        );

        if self.player.is_finished() && !self.player.is_paused() {
            ctx.proxy
                .send_event(NeothesiaEvent::MainMenu(Some(self.player.song().clone())))
                .ok();
        }
    }

    #[profiling::function]
    fn render<'pass>(&'pass mut self, rpass: &mut wgpu_jumpstart::RenderPass<'pass>) {
        self.quad_renderer_bg.render(rpass);
        self.waterfall.render(rpass);
        if let Some(note_labels) = self.note_labels.as_mut() {
            note_labels.render(rpass);
        }
        self.quad_renderer_fg.render(rpass);
        if let Some(glow) = &self.glow {
            glow.render(rpass);
        }
        self.text_renderer.render(rpass);

        self.nuon_renderer.render(rpass);
    }

    fn window_event(&mut self, ctx: &mut Context, event: &WindowEvent) {
        self.rewind_controller
            .handle_window_event(ctx, event, &mut self.player);

        if self.rewind_controller.is_rewinding() {
            self.keyboard.reset_notes();
        }

        if event.key_released(Key::Named(NamedKey::Escape)) && self.top_bar.is_hands_separator_active() {
            TopBar::close_hands_separator(self, ctx);
            return;
        }

        if self.top_bar.is_hands_separator_active() {
            // « Fractionner ici » (SPEC §5): key S adds a split at the
            // current playback time.
            if event.key_released(Key::Character("s")) {
                TopBar::add_split_here(self, ctx);
                return;
            }

            // Ignore clicks landing on the top bar itself.
            let cursor = ctx.window_state.cursor_logical_position;
            let outside_top_bar = cursor.y > TOP_BAR_HEIGHT;

            // Split cutoff line (SPEC §5): LMB = drag start, RMB = remove.
            // It takes priority over the note flip below.
            let on_split_line = outside_top_bar
                .then(|| Self::split_line_at(self, ctx, cursor.x, cursor.y))
                .flatten();

            if let Some((i, _)) = on_split_line {
                if event.left_mouse_pressed() {
                    self.hands_mode_drag_split = Some(i);
                }
                if event.right_mouse_released() {
                    let start = self.player.song().config.hand_splits[i].start;
                    log::info!("[hands] split supprimé à t={:?}", start);
                    self.player
                        .song_mut()
                        .config
                        .remove_split_at(start);
                    self.apply_hands_separator(ctx);
                }
            }

            if event.left_mouse_released() {
                self.hands_mode_drag_split = None;
            }

            // Dragging: the cutoff follows the cursor, snapped to the key
            // under it (SPEC §5).
            if self.hands_mode_drag_split.is_some() && event.cursor_moved() {
                let i = self
                    .hands_mode_drag_split
                    .expect("drag state set on left mouse press");
                let pitch = Self::pitch_at_cursor(self, cursor.x);
                let start = self.player.song().config.hand_splits[i].start;
                log::info!("[hands] coupure t={:?} → pitch {pitch}", start);
                self.player
                    .song_mut()
                    .config
                    .set_split_pitch(start, pitch);
                self.apply_hands_separator(ctx);
            }

            if on_split_line.is_none() {
                if let Some(idx) = outside_top_bar.then_some(self.hands_mode_hover).flatten() {
                    if event.left_mouse_released() {
                        let note = self.waterfall.notes().get(idx).expect("hovered note exists");
                        let current = self.player.song().config.effective_hand(idx, note);
                        let new_hand = if current == Hand::Left { Hand::Right } else { Hand::Left };
                        log::info!("[hands] flip note #{}: {:?} → {:?}", idx, current, new_hand);
                        self.player
                            .song_mut()
                            .config
                            .hand_overrides
                            .insert(idx, new_hand);
                        self.apply_hands_separator(ctx);
                    } else if event.right_mouse_released() {
                        let note = self.waterfall.notes().get(idx).expect("hovered note exists");
                        log::info!("[hands] jump note #{} → time {:?}", idx, note.start);
                        self.player.set_time(note.start);
                        self.keyboard.reset_notes();
                    }
                }
            }

            // Neutral zone (no note, no split line): LMB + vertical drag
            // navigates the song (down = forward, up = backward).
            let neutral = outside_top_bar
                && on_split_line.is_none()
                && self.hands_mode_hover.is_none();

            if neutral {
                if event.left_mouse_pressed() {
                    self.hands_mode_nav = Some(cursor.y);
                    self.hands_mode_nav_start_y = Some(cursor.y);
                }
            } else if self.hands_mode_nav.is_some() {
                // Cursor left the neutral zone mid-drag: abort navigation
                // (release will not resume a stale drag).
                self.hands_mode_nav = None;
                self.hands_mode_nav_start_y = None;
            }

            if neutral {
                if let Some(last_y) = self.hands_mode_nav {
                    if event.cursor_moved() {
                        Self::vertical_scrub(self, ctx, last_y, cursor.y);
                        self.hands_mode_nav = Some(cursor.y);
                    }
                    if event.left_mouse_released() {
                        let moved = self
                            .hands_mode_nav_start_y
                            .map(|start| (cursor.y - start).abs() > 10.0)
                            .unwrap_or(false);
                        self.hands_mode_nav = None;
                        self.hands_mode_nav_start_y = None;
                        // Double-tap (2nd release < 500 ms, no drag) on a
                        // neutral zone: validate the hand assignment without
                        // leaving the mode.
                        let now = Instant::now();
                        let is_double = self
                            .hands_mode_last_release
                            .map(|(t, m)| {
                                !m && now.duration_since(t) < Duration::from_millis(500)
                            })
                            .unwrap_or(false);
                        self.hands_mode_last_release = Some((now, moved));
                        if is_double {
                            self.hands_mode_last_release = None;
                            self.validate_hands(ctx);
                        }
                    }
                }
            }

            if event.window_resized() || event.scale_factor_changed() {
                self.resize(ctx);
            }

            super::handle_nuon_window_event(&mut self.nuon, event, ctx);
            return;
        }

        // Play mode: vertical drag above the keyboard navigates the song
        // (down = forward, up = backward). Reuses the hands-mode scrub; the
        // keyboard only reacts inside its own bbox, so no conflict.
        if !self.top_bar.is_hands_separator_active() {
            let cursor = ctx.window_state.cursor_logical_position;
            let above_keys = cursor.y > TOP_BAR_HEIGHT && cursor.y < self.keyboard.pos().y;
            if above_keys {
                if event.left_mouse_pressed() {
                    self.nav_last_y = Some(cursor.y);
                }
                if let Some(last_y) = self.nav_last_y {
                    if event.cursor_moved() {
                        Self::vertical_scrub(self, ctx, last_y, cursor.y);
                        self.nav_last_y = Some(cursor.y);
                    }
                    if event.left_mouse_released() {
                        self.nav_last_y = None;
                    }
                }
            } else if self.nav_last_y.is_some() {
                // Cursor left the zone mid-drag: abort navigation.
                self.nav_last_y = None;
            }
        }

        if event.back_mouse_pressed() || event.key_released(Key::Named(NamedKey::Escape)) {
            ctx.proxy
                .send_event(NeothesiaEvent::MainMenu(Some(self.player.song().clone())))
                .ok();
        }

        if event.key_released(Key::Named(NamedKey::Space)) {
            self.player.pause_resume();
        }

        handle_settings_input(ctx, &mut self.toast_manager, &mut self.waterfall, event);
        super::handle_pc_keyboard_to_midi_event(ctx, event);
        super::handle_mouse_to_midi_event(
            &mut self.keyboard,
            &mut self.mouse_to_midi_state,
            ctx,
            event,
        );

        if event.window_resized() || event.scale_factor_changed() {
            self.resize(ctx)
        }

        super::handle_nuon_window_event(&mut self.nuon, event, ctx);
    }

    fn midi_event(&mut self, _ctx: &mut Context, channel: u8, message: &MidiMessage) {
        self.player.user_midi_event(channel, message);
        self.keyboard.user_midi_event(message);
    }
}

fn handle_settings_input(
    ctx: &mut Context,
    toast_manager: &mut ToastManager,
    waterfall: &mut WaterfallRenderer,
    event: &WindowEvent,
) {
    if event.key_released(Key::Named(NamedKey::ArrowUp))
        || event.key_released(Key::Named(NamedKey::ArrowDown))
    {
        let amount = if ctx.window_state.modifiers_state.shift_key() {
            0.5
        } else {
            0.1
        };

        if event.key_released(Key::Named(NamedKey::ArrowUp)) {
            ctx.config
                .set_speed_multiplier(ctx.config.speed_multiplier() + amount);
        } else {
            ctx.config
                .set_speed_multiplier(ctx.config.speed_multiplier() - amount);
        }

        toast_manager.speed_toast(ctx.config.speed_multiplier());
        return;
    }

    if event.key_released(Key::Named(NamedKey::PageUp))
        || event.key_released(Key::Named(NamedKey::PageDown))
    {
        let amount = if ctx.window_state.modifiers_state.shift_key() {
            500.0
        } else {
            100.0
        };

        if event.key_released(Key::Named(NamedKey::PageUp)) {
            ctx.config
                .set_animation_speed(ctx.config.animation_speed() + amount);
        } else {
            ctx.config
                .set_animation_speed(ctx.config.animation_speed() - amount);
        }

        waterfall
            .pipeline()
            .set_speed(&ctx.gpu.queue, ctx.config.animation_speed());
        toast_manager.animation_speed_toast(ctx.config.animation_speed());
        return;
    }

    if let Some(ch @ ("_" | "-" | "+" | "=")) = event.character_released() {
        let amount = if ctx.window_state.modifiers_state.shift_key() {
            0.1
        } else {
            0.01
        };

        if matches!(ch, "-" | "_") {
            ctx.config
                .set_animation_offset(ctx.config.animation_offset() - amount);
        } else {
            ctx.config
                .set_animation_offset(ctx.config.animation_offset() + amount);
        }

        toast_manager.offset_toast(ctx.config.animation_offset());
    }
}

use std::collections::HashMap;
use std::time::{Duration, Instant};

use crate::{NeothesiaEvent, context::Context, icons, locals, song::{HandSplit, Section}};
use neothesia_core::config::Hand;

use super::{
    PlayingScene,
    animation::{Animated, Easing},
};

/// Hauteur totale de la top bar (boutons agrandis pour la navigation tactile tablette).
pub const TOP_BAR_HEIGHT: f32 = 150.0;

pub struct TopBar {
    pub topbar_expand_animation: Animated<bool, Instant>,
    is_expanded: bool,

    settings_animation: Animated<bool, Instant>,

    settings_active: bool,

    loop_active: bool,
    loop_section: Option<Section>,

    hands_separator_active: bool,
    hands_was_playing: bool,
    /// Snapshot of `hand_overrides`/`hand_splits` at mode entry, restored on
    /// « Annuler » (exit without saving — SPEC §5).
    hands_snapshot: Option<(HashMap<usize, Hand>, Vec<HandSplit>)>,

    /// Borne de début de la section en cours de définition (1er clic du bouton
    /// « Section ») ; le 2e clic ferme la section [début, fin] (SPEC §sections, mode marqueurs).
    pub section_pending_start: Option<Duration>,
}

impl TopBar {
    pub fn new() -> Self {
        Self {
            topbar_expand_animation: Animated::new(false)
                .duration(1000.)
                .easing(Easing::EaseOutExpo)
                .delay(30.0),
            settings_animation: Animated::new(false)
                .duration(1000.)
                .easing(Easing::EaseOutExpo)
                .delay(30.0),

            is_expanded: false,
            settings_active: false,

            loop_active: false,
            loop_section: None,

            hands_separator_active: false,
            hands_was_playing: false,
            hands_snapshot: None,

            section_pending_start: None,
        }
    }

    pub fn is_hands_separator_active(&self) -> bool {
        self.hands_separator_active
    }

    pub fn loop_active(&self) -> bool {
        self.loop_active
    }

    pub fn loop_section(&self) -> Option<Section> {
        self.loop_section
    }

    #[profiling::function]
    pub fn update(scene: &mut PlayingScene, ctx: &mut Context) {
        let PlayingScene { top_bar, .. } = scene;

        top_bar.is_expanded = true;

        top_bar
            .topbar_expand_animation
            .transition(top_bar.is_expanded, ctx.frame_timestamp);
        top_bar
            .settings_animation
            .transition(top_bar.settings_active, ctx.frame_timestamp);

        Self::ui(scene, ctx);
    }

    #[profiling::function]
    pub fn ui(this: &mut PlayingScene, ctx: &mut Context) {
        let mut ui = std::mem::replace(&mut this.nuon, nuon::Ui::new());

        // POC For sheet music symbol rendering
        if false {
            nuon::translate().y(100.0).build(&mut ui, |ui| {
                let spacing = 15.0;
                let half_spacing = spacing / 2.0;
                let y = 50.0;
                let x = 40.0;

                let color = [0; 3];

                nuon::quad()
                    .color([255; 3])
                    .pos(0.0, 0.0)
                    .size(250.0, 130.0)
                    .border_radius([0.0, 10.0, 10.0, 0.0])
                    .build(ui);

                // Staves
                for id in 0..5 {
                    nuon::quad()
                        .y(y - id as f32 * spacing + 39.0)
                        .height(1.0)
                        .width(250.0)
                        .color(color)
                        .build(ui);
                }

                let base = || half_spacing * 4.0;
                let pitch_y = |pitch: u8| base() - half_spacing * pitch as f32;

                nuon::leland()
                    .text(icons::sheet::g_clef())
                    .color(color)
                    .x(x)
                    .y(y)
                    .build(ui);

                let whole = icons::sheet::notehead_whole();

                for pitch in 0..10 {
                    let y = y + pitch_y(pitch);

                    nuon::leland()
                        .text(whole)
                        .color(color)
                        .x(x + 60.0 + 22.0 * (pitch % 2) as f32)
                        .y(y)
                        .build(ui);
                }
            });
        }

        nuon::translate()
            .y(this.top_bar.topbar_expand_animation.animate_bool(
                -TOP_BAR_HEIGHT + 5.0,
                0.0,
                ctx.frame_timestamp,
            ))
            .build(&mut ui, |ui| {
                Self::panel(this, ctx, ui);
            });

        this.nuon = ui;
    }

    fn panel(this: &mut PlayingScene, ctx: &mut Context, ui: &mut nuon::Ui) {
        let win_w = ctx.window_state.logical_size.width;

        nuon::quad()
            .size(win_w, TOP_BAR_HEIGHT)
            .color([37, 35, 42])
            .build(ui);

        // Rangée de boutons (centrée verticalement dans le haut de la top bar).
        nuon::translate().y(25.0).build(ui, |ui| {
            Self::panel_left(this, ctx, ui);
            Self::panel_center(this, ctx, ui);
            Self::panel_right(this, ctx, ui);
        });

        Self::settings_panel(this, ctx, ui);

        // ProggressBar (bande de bas, grille de mesures + sections)
        nuon::translate().y(TOP_BAR_HEIGHT - 50.0).build(ui, |ui| {
            Self::proggress_bar(this, ctx, ui);
        });
    }

    fn button() -> nuon::Button {
        nuon::button()
            .size(56.0, 50.0)
            .border_radius([8.0; 4])
    }

    fn panel_left(this: &mut PlayingScene, ctx: &mut Context, ui: &mut nuon::Ui) {
        if Self::button()
            .pos(12.0, 0.0)
            .icon(icons::left_arrow_icon())
            .build(ui)
        {
            ctx.proxy
                .send_event(NeothesiaEvent::MainMenu(Some(this.player.song().clone())))
                .ok();
        }

        // Boutons d'action du mode « mains » (visibles uniquement quand le mode est actif).
        if this.top_bar.hands_separator_active {
            nuon::translate().x(86.0).build(ui, |ui| {
                if nuon::button()
                    .size(150.0, 50.0)
                    .color([67, 67, 67])
                    .border_radius([8.0; 4])
                    .label("Fractionner ici")
                    .build(ui)
                {
                    Self::add_split_here(this, ctx);
                }

                if nuon::button()
                    .x(160.0)
                    .size(100.0, 50.0)
                    .color([67, 67, 67])
                    .border_radius([8.0; 4])
                    .label("Annuler")
                    .build(ui)
                {
                    Self::cancel_hands_separator(this, ctx);
                }
            });
        }
    }

    fn panel_center(this: &mut PlayingScene, ctx: &mut Context, ui: &mut nuon::Ui) {
        let win_w = ctx.window_state.logical_size.width;

        let bpm_w = 110.0;
        let seg = 56.0; // largeur d'un segment du pill tempo
        let pct_w = 110.0; // largeur du label « % »
        let pill_w = seg * 2.0 + pct_w;
        let metro_w = 44.0;
        let gap = 15.0;
        let total = bpm_w + gap + pill_w + gap + metro_w;
        let left = win_w / 2.0 - total / 2.0;

        // BPM effectif (base × vitesse), à gauche du pill.
        let bpm = (this
            .player
            .song()
            .file
            .tempo_track
            .initial_bpm()
            as f32
            * ctx.config.speed_multiplier())
            .round();
        nuon::translate().x(left).build(ui, |ui| {
            nuon::label()
                .text(format!("{} BPM", bpm))
                .bold(true)
                .size(bpm_w, 44.0)
                .text_justify(nuon::TextAlign::End)
                .build(ui);
        });

        // Pill tempo : — 100% +
        let pill_x = left + bpm_w + gap;
        nuon::translate().x(pill_x).build(ui, |ui| {
            if nuon::button()
                .size(seg, 44.0)
                .color([67, 67, 67])
                .hover_color([87, 87, 87])
                .preseed_color([97, 97, 97])
                .border_radius([10.0, 0.0, 0.0, 10.0])
                .icon(icons::minus_icon())
                .text_justify(nuon::TextAlign::Start)
                .build(ui)
            {
                ctx.config
                    .set_speed_multiplier(ctx.config.speed_multiplier() - 0.1);
            }

            nuon::label()
                .text(format!(
                    "{}%",
                    (ctx.config.speed_multiplier() * 100.0).round()
                ))
                .bold(true)
                .size(pct_w, 44.0)
                .x(seg)
                .build(ui);

            if nuon::button()
                .x(seg + pct_w)
                .size(seg, 44.0)
                .color([67, 67, 67])
                .hover_color([87, 87, 87])
                .preseed_color([97, 97, 97])
                .border_radius([0.0, 10.0, 10.0, 0.0])
                .icon(icons::plus_icon())
                .text_justify(nuon::TextAlign::End)
                .build(ui)
            {
                ctx.config
                    .set_speed_multiplier(ctx.config.speed_multiplier() + 0.1);
            }
        });

        // Métronome, à droite du pill : cycle 0→33→66→100 % ; grisée à 0.
        let metro_x = pill_x + pill_w + gap;
        nuon::translate().x(metro_x).build(ui, |ui| {
            if nuon::click_area("MetronomeButton")
                .size(metro_w, 44.0)
                .build(ui)
                .is_clicked()
            {
                this.cycle_metronome();
            }
            nuon::image(this.metronome_icon)
                .size(metro_w, 44.0)
                .build(ui);
            if this.metronome_level() == 0 {
                nuon::quad()
                    .size(metro_w, 44.0)
                    .color([0.15, 0.15, 0.15, 0.7])
                    .build(ui);
            }
        });
    }

    fn panel_right(this: &mut PlayingScene, ctx: &mut Context, ui: &mut nuon::Ui) {
        let win_w = ctx.window_state.logical_size.width;

        nuon::translate().x(win_w).build(ui, |ui| {
            // Play (vert) — le plus à droite.
            nuon::translate().x(-92.0).build(ui, |ui| {
                if nuon::button()
                    .size(72.0, 50.0)
                    .color([46, 184, 74])
                    .hover_color([70, 200, 94])
                    .border_radius([8.0; 4])
                    .icon(if this.player.is_paused() {
                        icons::play_icon()
                    } else {
                        icons::pause_icon()
                    })
                    .build(ui)
                {
                    this.player.pause_resume();
                }
            });

            // Settings (orange).
            nuon::translate().x(-160.0).build(ui, |ui| {
                if nuon::button()
                    .size(56.0, 50.0)
                    .color([249, 115, 22])
                    .hover_color([255, 140, 50])
                    .border_radius([8.0; 4])
                    .icon(if this.top_bar.settings_active {
                        icons::gear_fill_icon()
                    } else {
                        icons::gear_icon()
                    })
                    .build(ui)
                {
                    this.top_bar.settings_active = !this.top_bar.settings_active;
                }
            });

            // « Loop » (jaune, SPEC §sections) : boucle la section visible.
            nuon::translate().x(-262.0).build(ui, |ui| {
                if nuon::button()
                    .size(90.0, 50.0)
                    .color(if this.top_bar.loop_active {
                        [255, 128, 0]
                    } else {
                        [255, 193, 7]
                    })
                    .hover_color(if this.top_bar.loop_active {
                        [255, 150, 30]
                    } else {
                        [255, 230, 120]
                    })
                    .border_radius([8.0; 4])
                    .label("Loop")
                    .build(ui)
                {
                    Self::toggle_loop(this, ctx);
                }
            });

            // « Hands » (teal) : mode d'assignation des mains.
            nuon::translate().x(-330.0).build(ui, |ui| {
                if nuon::button()
                    .size(56.0, 50.0)
                    .color(if this.top_bar.hands_separator_active {
                        [93, 188, 255]
                    } else {
                        [20, 130, 160]
                    })
                    .hover_color([40, 170, 200])
                    .border_radius([8.0; 4])
                    .icon(icons::note_list_icon())
                    .build(ui)
                {
                    if this.top_bar.hands_separator_active {
                        Self::close_hands_separator(this, ctx);
                    } else {
                        this.top_bar.hands_separator_active = true;
                        this.top_bar.hands_was_playing = !this.player.is_paused();
                        this.top_bar.hands_snapshot = Some((
                            this.player.song().config.hand_overrides.clone(),
                            this.player.song().config.hand_splits.clone(),
                        ));
                        if this.top_bar.hands_was_playing {
                            this.player.pause();
                            this.keyboard.reset_notes();
                        }
                        log::trace!("[hands] mode activé (lecture en pause: {})", this.top_bar.hands_was_playing);
                    }
                }
            });

            // « ✕ » (rouge): delete the visible section (SPEC §sections).
            nuon::translate().x(-402.0).build(ui, |ui| {
                if nuon::button()
                    .size(60.0, 50.0)
                    .color([220, 53, 69])
                    .hover_color([230, 80, 90])
                    .border_radius([8.0; 4])
                    .build(ui)
                {
                    Self::remove_section(this, ctx);
                }
                nuon::image(this.logo_suppr)
                    .x((60.0 - 28.0) / 2.0)
                    .y((50.0 - 28.0) / 2.0)
                    .size(28.0, 28.0)
                    .build(ui);
            });

            // « Section » (vert): create a loop section at the playhead (SPEC §sections).
            nuon::translate().x(-524.0).build(ui, |ui| {
                if nuon::button()
                    .size(110.0, 50.0)
                    .color([46, 184, 74])
                    .hover_color([70, 200, 94])
                    .border_radius([8.0; 4])
                    .label("Section")
                    .build(ui)
                {
                    Self::add_section(this, ctx);
                }
            });
        });
    }

    fn settings_panel(this: &mut PlayingScene, ctx: &mut Context, ui: &mut nuon::Ui) {
        let width = 280.0;
        let offset = this
            .top_bar
            .settings_animation
            .animate_bool(0.0, width, ctx.frame_timestamp);

        nuon::translate()
            .x(ctx.window_state.logical_size.width - offset)
            .y(TOP_BAR_HEIGHT)
            .build(ui, |ui| {
                // Gap
                nuon::translate().y(5.0).add_to_current(ui);

                nuon::quad()
                    .size(width, 100.0)
                    .color([37, 35, 42])
                    .border_radius([10.0, 0.0, 0.0, 10.0])
                    .build(ui);

                nuon::translate().x(15.0).build(ui, |ui| {
                    nuon::settings_section(locals::playing::display())
                        .width(width - 30.0)
                        .build(ui, |ui, rows, _| {
                            if nuon::settings_row_toggler()
                                .title(locals::playing::chord_identifier())
                                .subtitle(locals::playing::chord_identifier_subtitle())
                                .value(ctx.config.chord_identifier())
                                .build(ui, rows)
                            {
                                ctx.config
                                    .set_chord_identifier(!ctx.config.chord_identifier());
                            }
                            if nuon::settings_row_toggler()
                                .title(locals::playing::deduced_chords())
                                .subtitle(locals::playing::deduced_chords_subtitle())
                                .value(ctx.config.deduced_chords())
                                .build(ui, rows)
                            {
                                ctx.config
                                    .set_deduced_chords(!ctx.config.deduced_chords());
                            }
                        });
                });
            });
    }

    fn proggress_bar(this: &mut PlayingScene, ctx: &mut Context, ui: &mut nuon::Ui) {
        let h = 45.0;
        let w = ctx.window_state.logical_size.width;

        Self::proggress_bar_bg(this, ctx, ui, w, h);
    }

    fn proggress_bar_bg(
        this: &mut PlayingScene,
        ctx: &mut Context,
        ui: &mut nuon::Ui,
        w: f32,
        h: f32,
    ) {
        let progress_w = w * this.player.percentage();

        match nuon::click_area("ProggressBar").size(w, h).build(ui) {
            nuon::ClickAreaEvent::PressStart { .. } => {
                if !this.rewind_controller.is_rewinding() {
                    this.rewind_controller.start_mouse_rewind(&mut this.player);

                    let x = ctx.window_state.cursor_logical_position.x;
                    let w = ctx.window_state.logical_size.width;

                    let p = x / w;
                    this.player.set_percentage_time(p);
                    this.keyboard.reset_notes();
                }
            }
            nuon::ClickAreaEvent::PressEnd { .. } => {
                this.rewind_controller.stop_rewind(&mut this.player);
            }
            nuon::ClickAreaEvent::Idle { .. } => {}
        }

        nuon::quad()
            .size(progress_w, h)
            .color([56, 145, 255])
            .build(ui);

        for m in this.player.song().file.measures.iter() {
            let length = this.player.length().as_secs_f32();
            let start = this.player.leed_in().as_secs_f32() / length;
            let measure = m.as_secs_f32() / length;

            let x = (start + measure) * w;

            let light_measure = nuon::Color::new(1.0, 1.0, 1.0, 0.5);
            let dark_measure = nuon::Color::new(0.4, 0.4, 0.4, 1.0);

            let color = if x < progress_w {
                light_measure
            } else {
                dark_measure
            };

            nuon::quad().x(x).size(1.0, h).color(color).build(ui);
        }

        // Bandes des sections de loop, même alternance orange/vert que la zone
        // principale (opacité réduite, rappel dans la frise).
        let length = this.player.length().as_secs_f32().max(1e-6);
        let li = this.player.leed_in().as_secs_f32() / length;
        for (i, s) in this.sections.as_slice().iter().enumerate() {
            let x0 = (li + s.start.as_secs_f32() / length) * w;
            let x1 = (li + s.end.as_secs_f32() / length) * w;
            let (r, g, b) = if i % 2 == 0 {
                (1.0, 0.647, 0.0)
            } else {
                (0.30, 0.80, 0.30)
            };
            nuon::quad()
                .x(x0)
                .size((x1 - x0).max(2.0), h)
                .color(nuon::Color::new(r, g, b, 0.35))
                .build(ui);
        }
    }

    /// « Section » (SPEC §sections, mode marqueurs) : chaque clic pose une
    /// borne ; la borne précédente ferme la section [précédente, actuelle].
    /// 1er clic = borne seule, 2e = section 1, 3e = section 2, etc. La borne
    /// en attente est tracée en jaune par draw_sections ; les sections
    /// chevauchantes sont supprimées (Sections::add).
    pub fn add_section(this: &mut PlayingScene, ctx: &mut Context) {
        let t = (this.player.time_without_lead_in() + ctx.config.animation_offset()).max(0.0);
        let t = snap_to_measure(&this.player.song().file.measures, Duration::from_secs_f32(t));
        if let Some(prev) = this.top_bar.section_pending_start {
            let (a, b) = (prev.min(t), prev.max(t));
            if b - a >= Duration::from_millis(50) {
                log::trace!("[sections] section fermée {a:?}..{b:?}");
                this.sections.add(a, b);
                TopBar::save_sections_file(this);
            } else {
                log::trace!("[sections] section trop courte ignorée ({a:?}..{b:?})");
            }
        }
        this.top_bar.section_pending_start = Some(t);
        log::trace!("[sections] borne posée à {t:?}");
    }

    /// Sauvegarde les sections courantes dans le sidecar JSON de la chanson.
    pub fn save_sections_file(this: &PlayingScene) {
        let Some(path) = this.player.song().file.path.as_ref() else {
            return;
        };
        crate::sections_io::save_sections(path, this.sections.as_slice());
    }

    /// « Loop » (SPEC §sections) : active/désactive la boucle de la section visible.
    pub fn toggle_loop(this: &mut PlayingScene, ctx: &mut Context) {
        if this.top_bar.loop_active {
            this.top_bar.loop_active = false;
            this.top_bar.loop_section = None;
            this.loop_gap = std::time::Duration::ZERO;
            log::trace!("[sections] loop désactivée");
            return;
        }
        let win_h = ctx.window_state.logical_size.height;
        let speed = ctx.config.animation_speed() / ctx.window_state.scale_factor as f32;
        let time = (this.player.time_without_lead_in() + ctx.config.animation_offset()).max(0.0);
        let keyboard_top = win_h - win_h / 5.0;
        let view_start = Duration::from_secs_f32(time);
        let view_end = Duration::from_secs_f32(time + keyboard_top / speed.abs());
        // Section dont la borne de DÉBUT est la plus proche du clavier
        // (le clavier = tête de lecture, temps musical `time`).
        let mut best: Option<Section> = None;
        for s in this.sections.as_slice() {
            if s.end < view_start || s.start > view_end {
                continue; // hors écran
            }
            let d = (s.start.as_secs_f32() - view_start.as_secs_f32()).abs();
            if best.map(|b| d < (b.start.as_secs_f32() - view_start.as_secs_f32()).abs())
                .unwrap_or(true)
            {
                best = Some(*s);
            }
        }
        if let Some(section) = best {
            this.top_bar.loop_active = true;
            this.top_bar.loop_section = Some(section);
            // Si la tête de lecture est hors section, repart un peu avant le
            // début de la section (référentiel absolu = musical + lead-in) :
            // sans ce pré-roulement, la note posée pile sur `section.start`
            // serait déclenchée au même instant que le saut et ne sonnerait pas.
            let pre_roll = Duration::from_millis(250);
            let start = section.start.checked_sub(pre_roll).unwrap_or_default();
            let lead_in = this.player.lead_in();
            let t = this.player.time();
            if t < start + lead_in || t >= section.end + lead_in {
                this.player.set_time(start + lead_in);
                this.keyboard.reset_notes();
            }
            log::trace!("[sections] loop activée {:?}", section);
        } else {
            log::trace!("[sections] aucune section visible pour la loop");
        }
    }

    /// « ✕ » (SPEC §sections) : supprime la section visible (majorité >50 % écran).
    pub fn remove_section(this: &mut PlayingScene, ctx: &mut Context) {
        let win_h = ctx.window_state.logical_size.height;
        let speed = ctx.config.animation_speed() / ctx.window_state.scale_factor as f32;
        let time = (this.player.time_without_lead_in() + ctx.config.animation_offset()).max(0.0);
        let keyboard_top = win_h - win_h / 5.0;
        let view_start = Duration::from_secs_f32(time);
        let view_end = Duration::from_secs_f32(time + keyboard_top / speed.abs());
        if let Some(section) = this.sections.most_visible(view_start, view_end) {
            let section = *section;
            this.sections.remove_at(section.start);
            TopBar::save_sections_file(this);
            log::trace!("[sections] section supprimée {:?}", section);
            // Si la loop portait sur cette section, l'arrêter.
            if this.top_bar.loop_section == Some(section) {
                this.top_bar.loop_active = false;
                this.top_bar.loop_section = None;
            }
        } else {
            log::trace!("[sections] aucune section visible à supprimer");
        }
    }

    /// « Fractionner ici » (SPEC §5): adds a split at the current playback
    /// time, then re-applies the hand mapping (waterfall + keyboard).
    pub fn add_split_here(this: &mut PlayingScene, ctx: &mut Context) {
        let time = (this.player.time_without_lead_in() + ctx.config.animation_offset()).max(0.0);
        log::trace!("[hands] fractionner à t={:.2}s", time);
        this.player
            .song_mut()
            .config
            .add_split(Duration::from_secs_f32(time));
        this.apply_hands_separator(ctx);
    }

    /// « Annuler » (SPEC §5): restores the snapshot taken at mode entry and
    /// exits WITHOUT saving.
    pub fn cancel_hands_separator(this: &mut PlayingScene, ctx: &mut Context) {
        if let Some((overrides, splits)) = this.top_bar.hands_snapshot.take() {
            let config = &mut this.player.song_mut().config;
            config.hand_overrides = overrides;
            config.hand_splits = splits;
        }
        this.top_bar.hands_separator_active = false;
        this.apply_hands_separator(ctx);

        if this.top_bar.hands_was_playing {
            this.player.pause_resume();
            this.keyboard.reset_notes();
        }
        this.top_bar.hands_was_playing = false;
        log::trace!("[hands] mode annulé (sans sauvegarde)");
    }

    /// Closes the hands separator panel and re-applies the hand mapping.
    pub fn close_hands_separator(this: &mut PlayingScene, ctx: &mut Context) {
        this.save_hands(ctx);
        this.top_bar.hands_separator_active = false;
        this.apply_hands_separator(ctx);

        if this.top_bar.hands_was_playing {
            this.player.pause_resume();
            this.keyboard.reset_notes();
        }
        this.top_bar.hands_was_playing = false;
        log::trace!("[hands] mode désactivé");
    }
}

/// Snap `t` sur la mesure MIDI la plus proche (listes triées, partition_point).
fn snap_to_measure(measures: &[Duration], t: Duration) -> Duration {
    if measures.is_empty() {
        return t;
    }
    let idx = measures.partition_point(|m| *m <= t);
    match (measures.get(idx), measures.get(idx.saturating_sub(1))) {
        (Some(next), Some(prev)) if next != prev => {
            let d_prev = (t.as_secs_f64() - prev.as_secs_f64()).abs();
            let d_next = (next.as_secs_f64() - t.as_secs_f64()).abs();
            if d_prev <= d_next { *prev } else { *next }
        }
        (Some(next), _) => *next,
        (None, Some(prev)) => *prev,
        (None, None) => t,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snap_nearest_measure() {
        let measures: Vec<Duration> = [0.0, 1.0, 2.0, 3.0].map(Duration::from_secs_f32).to_vec();
        assert_eq!(snap_to_measure(&measures, Duration::from_millis(900)), Duration::from_secs(1));
        assert_eq!(snap_to_measure(&measures, Duration::from_millis(1100)), Duration::from_secs(1));
        assert_eq!(snap_to_measure(&measures, Duration::from_secs(3)), Duration::from_secs(3));
    }

    #[test]
    fn snap_edges_and_empty() {
        let measures: Vec<Duration> = [1.0, 2.0].map(Duration::from_secs_f32).to_vec();
        // Avant la 1ʳᵉ mesure → 1ʳᵉ mesure.
        assert_eq!(snap_to_measure(&measures, Duration::from_secs_f32(0.4)), Duration::from_secs(1));
        // Après la dernière → dernière.
        assert_eq!(snap_to_measure(&measures, Duration::from_secs_f32(5.0)), Duration::from_secs(2));
        // Liste vide → inchangé.
        assert_eq!(snap_to_measure(&[], Duration::from_secs_f32(1.234)), Duration::from_secs_f32(1.234));
    }
}

use std::collections::HashMap;
use std::time::{Duration, Instant};

use crate::{NeothesiaEvent, context::Context, icons, locals, song::HandSplit};
use neothesia_core::config::Hand;

use super::{
    PlayingScene,
    animation::{Animated, Easing},
};

pub struct TopBar {
    pub topbar_expand_animation: Animated<bool, Instant>,
    is_expanded: bool,

    settings_animation: Animated<bool, Instant>,

    settings_active: bool,

    looper_active: bool,
    loop_start: Duration,
    loop_end: Duration,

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

            looper_active: false,
            loop_start: Duration::ZERO,
            loop_end: Duration::ZERO,

            hands_separator_active: false,
            hands_was_playing: false,
            hands_snapshot: None,

            section_pending_start: None,
        }
    }

    pub fn is_looper_active(&self) -> bool {
        self.looper_active
    }

    pub fn is_hands_separator_active(&self) -> bool {
        self.hands_separator_active
    }

    pub fn loop_start_timestamp(&self) -> Duration {
        self.loop_start
    }

    pub fn loop_end_timestamp(&self) -> Duration {
        self.loop_end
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
                -75.0 + 5.0,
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
            .size(win_w, 30.0 + 45.0)
            .color([37, 35, 42])
            .build(ui);

        Self::panel_left(this, ctx, ui);
        Self::panel_center(this, ctx, ui);
        Self::panel_right(this, ctx, ui);
        Self::settings_panel(this, ctx, ui);

        // ProggressBar
        nuon::translate().y(30.0).build(ui, |ui| {
            Self::proggress_bar(this, ctx, ui);
        });
    }

    fn button() -> nuon::Button {
        nuon::button().size(30.0, 30.0).border_radius([5.0; 4])
    }

    fn panel_left(this: &mut PlayingScene, ctx: &mut Context, ui: &mut nuon::Ui) {
        if Self::button().icon(icons::left_arrow_icon()).build(ui) {
            ctx.proxy
                .send_event(NeothesiaEvent::MainMenu(Some(this.player.song().clone())))
                .ok();
        }
    }

    fn panel_center(_this: &mut PlayingScene, ctx: &mut Context, ui: &mut nuon::Ui) {
        let win_w = ctx.window_state.logical_size.width;
        let pill_w = 45.0 * 2.0;

        nuon::translate()
            .x(win_w / 2.0 - pill_w / 2.0)
            .y(5.0)
            .build(ui, |ui| {
                if nuon::button()
                    .size(45.0, 20.0)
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
                    .size(45.0 * 2.0, 20.0)
                    .build(ui);

                if nuon::button()
                    .size(45.0, 20.0)
                    .x(45.0)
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
    }

    fn panel_right(this: &mut PlayingScene, ctx: &mut Context, ui: &mut nuon::Ui) {
        nuon::translate()
            .x(ctx.window_state.logical_size.width)
            .build(ui, |ui| {
                nuon::translate().x(-30.0).add_to_current(ui);

                // « Section » (green): create a loop section at the playhead (SPEC §sections).
                nuon::translate().x(-200.0).build(ui, |ui| {
                    if nuon::button()
                        .size(90.0, 30.0)
                        .color([46, 184, 74])
                        .hover_color([70, 200, 94])
                        .border_radius([5.0; 4])
                        .label("Section")
                        .build(ui)
                    {
                        Self::add_section(this, ctx);
                    }
                });

                if this.top_bar.hands_separator_active {
                    log::trace!(
                        "[hands] top_bar: draw buttons, win_w={}",
                        ctx.window_state.logical_size.width
                    );
                    nuon::translate().x(-320.0).build(ui, |ui| {
                        if nuon::button()
                            .size(110.0, 30.0)
                            .color([67, 67, 67])
                            .border_radius([5.0; 4])
                            .label("Fractionner ici")
                            .build(ui)
                        {
                            Self::add_split_here(this, ctx);
                        }

                        if nuon::button()
                            .x(-80.0)
                            .size(70.0, 30.0)
                            .color([67, 67, 67])
                            .border_radius([5.0; 4])
                            .label("Annuler")
                            .build(ui)
                        {
                            Self::cancel_hands_separator(this, ctx);
                        }
                    });
                }

                if Self::button()
                    .color(if this.top_bar.hands_separator_active {
                        [93, 188, 255]
                    } else {
                        [0; 3]
                    })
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

                nuon::translate().x(-30.0).add_to_current(ui);

                if Self::button()
                    .icon(if this.top_bar.settings_active {
                        icons::gear_fill_icon()
                    } else {
                        icons::gear_icon()
                    })
                    .build(ui)
                {
                    this.top_bar.settings_active = !this.top_bar.settings_active;
                }

                nuon::translate().x(-30.0).add_to_current(ui);

                if Self::button().icon(icons::repeat_icon()).build(ui) {
                    this.top_bar.looper_active = !this.top_bar.looper_active;

                    // Looper enabled for the first time
                    if this.top_bar.looper_active
                        && this.top_bar.loop_start.is_zero()
                        && this.top_bar.loop_end.is_zero()
                    {
                        this.top_bar.loop_start = this.player.time();
                        this.top_bar.loop_end = this.player.time() + Duration::from_secs(5);
                    }
                }

                nuon::translate().x(-30.0).add_to_current(ui);

                if Self::button()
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
    }

    fn settings_panel(this: &mut PlayingScene, ctx: &mut Context, ui: &mut nuon::Ui) {
        let width = 280.0;
        let offset = this
            .top_bar
            .settings_animation
            .animate_bool(0.0, width, ctx.frame_timestamp);

        nuon::translate()
            .x(ctx.window_state.logical_size.width - offset)
            .y(75.0)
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
                        });
                });
            });
    }

    fn proggress_bar(this: &mut PlayingScene, ctx: &mut Context, ui: &mut nuon::Ui) {
        let h = 45.0;
        let w = ctx.window_state.logical_size.width;

        let render_looper = Self::proggress_bar_looper(this, ctx, ui, w, h);

        Self::proggress_bar_bg(this, ctx, ui, w, h);

        render_looper(ui);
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
    }

    fn proggress_bar_looper<'a>(
        this: &mut PlayingScene,
        ctx: &mut Context,
        ui: &mut nuon::Ui,
        w: f32,
        h: f32,
    ) -> impl FnOnce(&mut nuon::Ui) + 'a {
        let loop_start = this.top_bar.loop_start;
        let loop_start = this.player.time_to_percentage(&loop_start) * w;

        let loop_end = this.top_bar.loop_end;
        let loop_end = this.player.time_to_percentage(&loop_end) * w;

        let loop_h = h + 10.0;

        let looper_active = this.top_bar.looper_active;

        let (loop_start_ev, loop_end_ev) = if looper_active {
            let loop_start_ev = nuon::click_area("LooperStart")
                .x(loop_start)
                .width(5.0)
                .height(loop_h)
                .build(ui);
            let loop_end_ev = nuon::click_area("LooperEnd")
                .x(loop_end)
                .width(5.0)
                .height(loop_h)
                .build(ui);
            (loop_start_ev, loop_end_ev)
        } else {
            (nuon::ClickAreaEvent::null(), nuon::ClickAreaEvent::null())
        };

        if loop_start_ev.is_pressed() {
            let x = ctx.window_state.cursor_logical_position.x;
            let w = ctx.window_state.logical_size.width;
            let p = x / w;

            if p * w < loop_end - 10.0 {
                this.top_bar.loop_start = this.player.percentage_to_time(p);
            }
        }

        if loop_end_ev.is_pressed() {
            let x = ctx.window_state.cursor_logical_position.x;
            let w = ctx.window_state.logical_size.width;
            let p = x / w;

            if p * w > loop_start + 10.0 {
                this.top_bar.loop_end = this.player.percentage_to_time(p);
            }
        }

        // render
        move |ui| {
            if !looper_active {
                return;
            }

            let color = [255, 56, 187];
            let white = [255; 3];

            nuon::quad()
                .x(loop_start)
                .width(loop_end - loop_start)
                .height(loop_h)
                .color([255, 56, 187, 90])
                .build(ui);

            nuon::quad()
                .x(loop_start)
                .width(5.0)
                .height(loop_h)
                .color(
                    if loop_start_ev.is_hovered() || loop_start_ev.is_pressed() {
                        white
                    } else {
                        color
                    },
                )
                .build(ui);

            nuon::quad()
                .x(loop_end)
                .width(5.0)
                .height(loop_h)
                .color(if loop_end_ev.is_hovered() || loop_end_ev.is_pressed() {
                    white
                } else {
                    color
                })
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
        let t = Duration::from_secs_f32(t);
        if let Some(prev) = this.top_bar.section_pending_start {
            let (a, b) = (prev.min(t), prev.max(t));
            if b - a >= Duration::from_millis(50) {
                log::trace!("[sections] section fermée {a:?}..{b:?}");
                this.sections.add(a, b);
            } else {
                log::trace!("[sections] section trop courte ignorée ({a:?}..{b:?})");
            }
        }
        this.top_bar.section_pending_start = Some(t);
        log::trace!("[sections] borne posée à {t:?}");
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

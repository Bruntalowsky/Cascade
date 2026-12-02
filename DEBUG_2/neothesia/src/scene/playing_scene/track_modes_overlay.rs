use crate::{context::Context, song::PlayerConfig};
use super::PlayingScene;

/// Largeur / hauteur des boutons d'overlay (zone de tap large, tactile).
const BTN_W: f32 = 170.0;
const BTN_H: f32 = 54.0;
/// Marge du bord de l'écran.
const MARGIN: f32 = 12.0;

/// Couleurs des deux états (switch visuel pour s'y retrouver).
const AUTO_PLAY_COLOR: [u8; 3] = [46, 184, 74]; // vert
const PLAY_ALONG_COLOR: [u8; 3] = [0, 172, 190]; // cyan

/// Overlay de mode de lecture sur la page de jeu : un bouton par piste
/// extrême — la 1ʳᵉ à gauche, la dernière à droite. Chaque bouton bascule
/// entre « Auto Play » (lecture continue) et « Play Along » (lecture qui
/// attend la touche). La couleur change avec l'état.
pub fn overlay(this: &mut PlayingScene, ctx: &mut Context) {
    let tracks_len = this.player.song().config.tracks.len();
    if tracks_len == 0 {
        return;
    }

    let win_w = ctx.window_state.logical_size.width;
    let win_h = ctx.window_state.logical_size.height;
    let y = win_h / 2.0 - BTN_H / 2.0;

    let last = tracks_len - 1;
    // (index du tableau `config.tracks`, x de gauche).
    let positions: [(usize, f32); 2] = [
        (0, MARGIN),
        (last, win_w - MARGIN - BTN_W),
    ];

    for &(idx, x) in positions.iter() {
        // Piste unique : on ne dessine que le bouton de gauche.
        if last == 0 && x != MARGIN {
            continue;
        }

        // État courant lu (emprunt immuable) avant tout écrit.
        let is_human = this.player.song().config.tracks[idx].player == PlayerConfig::Human;
        let (label, color): (&str, [u8; 3]) = if is_human {
            ("Play Along", PLAY_ALONG_COLOR)
        } else {
            ("Auto Play", AUTO_PLAY_COLOR)
        };

        // ID explicite stable et distinct par piste : sans `.id(...)`, nuon
        // dérive l'ID du bouton sur son label (`Id::hash(label)`). Deux boutons
        // dans le même état (« Auto Play ») partagent alors le même ID, et le
        // premier construit avale le `PressEnd` du second → l'autre reste inactif.
        if this.nuon.mouse_pressed {
            let c = ctx.window_state.cursor_logical_position;
            log::info!(
                "[overlay] press idx={idx} rect=({x},{y},{BTN_W},{BTN_H}) cursor=({},{}) hovered={:?} active={:?}",
                c.x, c.y, this.nuon.hovered, this.nuon.active
            );
        }
        if nuon::button()
            .id(nuon::Id::hash(format!("track_mode_{}", idx)))
            .pos(x, y)
            .size(BTN_W, BTN_H)
            .color(color)
            .hover_color([90, 90, 90])
            .border_radius([10.0; 4])
            .label(label)
            .build(&mut this.nuon)
        {
            let new_player = if is_human {
                PlayerConfig::Auto
            } else {
                PlayerConfig::Human
            };
            this.player
                .song_mut()
                .config
                .tracks[idx]
                .player = new_player;
        }
    }
}

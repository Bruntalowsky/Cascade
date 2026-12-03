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
    // Les boutons pilotent les pistes *sonores* (celles avec des notes, hors
    // batterie), pas les positions brutes du tableau : un fichier peut contenir
    // une piste tempo/contrôleur muette en tête. On cible la 1ʳᵉ et la dernière
    // piste sonore — les 2 voix que l'utilisateur veut piloter séparément.
    let musical = this.player.song().file.musical_track_ids();
    if musical.is_empty() {
        return;
    }

    let win_w = ctx.window_state.logical_size.width;
    let win_h = ctx.window_state.logical_size.height;
    let y = win_h / 2.0 - BTN_H / 2.0;

    // 1ʳᵉ piste sonore → bouton gauche, dernière piste sonore → bouton droit.
    // Une seule piste sonore → un seul bouton (gauche).
    let first = musical[0];
    let last = *musical.last().expect("musical non vide");
    // (track_id, x de gauche)
    // Inversé : 1ʳᵉ piste sonore → bouton DROITE, dernière → bouton GAUCHE
    // (conforme au mapping visuel : violet à gauche, bleu à droite).
    let positions: Vec<(usize, f32)> = if first == last {
        vec![(first, MARGIN)]
    } else {
        vec![(last, MARGIN), (first, win_w - MARGIN - BTN_W)]
    };

    for &(track_id, x) in positions.iter() {
        // État courant lu (emprunt immuable) avant tout écrit.
        let is_human = this
            .player
            .song()
            .config
            .tracks
            .iter()
            .find(|t| t.track_id == track_id)
            .map(|t| t.player == PlayerConfig::Human)
            .unwrap_or(false);
        let (label, color): (&str, [u8; 3]) = if is_human {
            ("Play Along", PLAY_ALONG_COLOR)
        } else {
            ("Auto Play", AUTO_PLAY_COLOR)
        };

        // ID explicite stable et distinct par piste : sans `.id(...)`, nuon
        // dérive l'ID du bouton sur son label (`Id::hash(label)`). Deux boutons
        // dans le même état (« Auto Play ») partagent alors le même ID, et le
        // premier construit avale le `PressEnd` du second → l'autre reste inactif.
        if nuon::button()
            .id(nuon::Id::hash(format!("track_mode_{}", track_id)))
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
            if let Some(t) = this
                .player
                .song_mut()
                .config
                .tracks
                .iter_mut()
                .find(|t| t.track_id == track_id)
            {
                t.player = new_player;
            }
        }
    }
}

# Problème
En mode mains (overlay séparateur), deux fonctions ne marchent pas :
1. **Drag vertical sur zone neutre** (sens BAS = avancer) : le premier mouvement de souris positionne le temps à t=1.36s, puis **tous les mouvements suivants reviennent à t=0.00s** malgré un y croissant (drag vers le bas). La chanson ne navigue pas.
2. **Double-clic sur zone neutre** : la validation écrit bien le MIDI (log `assignation validée` ×3, `sauvegarde OK 1979 notes`), mais l'utilisateur ne voit PAS les notes changer de main dans le waterfall. Un fix « option B » (rechargement en place via `replace_song` + rebuild waterfall) vient d'être appliqué (commit 090a42f) **mais n'a pas encore été testé par l'utilisateur**.

# Étape du plan
Étape 5 du plan « Overlay : validation double-clic + navigation drag vertical » (docs/PLAN.md) — Vérification utilisateur (STOP).

# Ce qui a été essayé
- Étape 1-3 : champs de navigation (`hands_mode_nav`, `hands_mode_nav_moved`, `hands_mode_last_release`), `vertical_scrub`, bloc zone neutre dans `window_event`, double-clic = 2ᵉ LMB release < 350 ms sans déplacement.
- `vertical_scrub` initial : `t = time_without_lead_in() + (new_y - last_y)/|speed|`, clamp `[0, length()]`, `set_time(t)`.
- Log du test utilisateur (sortie.txt) : **1ᵉ ligne `nav: y 185→187, t=1.36s`, puis 252 lignes `t=0.00s`** avec y croissant 187→337.
- Option A (double-clic = commit seul, pas de reload) → invalidée utilisateur : l'utilisateur ne voit pas les notes changer de main.
- **Fixs du commit 090a42f (non testés)** :
  - `validate_hands` → option B : commit + `MidiPlayer::replace_song` (rebuild `PlaybackState` avec leed_in conservé) + rebuild waterfall/guidelines/note_labels + `apply_hands_separator`.
  - `vertical_scrub` : log enrichi `raw_t={raw_t:.3}s len={len:.1}s speed={speed:.0}` — **ce log n'est PAS encore dans sortie.txt** (log précédent).

# Hypothèses
- **Drag (cause probable, forte) — mélange de référentiels temporels** : `vertical_scrub` calcule `t` dans le référentiel *sans lead-in* (`time_without_lead_in()` = `playback.time() − leed_in`, leed_in = 3 s) mais `MidiPlayer::set_time` reçoit un temps **absolu** (avec lead-in). Séquence reconstituée : au 1ᵉʳ scrub, `playback.time()` ≈ 4.36 s → `t = 1.36 + Δ` → `set_time(1.36 s)` → maintenant `playback.time() = 1.36 s` **absolu** → `time_without_lead_in() = 1.36 − 3.0 = −1.64` → clamp à **0**. Tous les scrubs suivants partent de 0 et restent clamps à 0 car Δ ≈ 0.02 s/événement. **Fix candidat** : soit `t = playback.time() + Δ` (référentiel absolu, clamp `[0, length()]`), soit `set_time(leed_in + t)`.
- **Double-clic** : l'option B implémentée (rebuild waterfall en place) devrait résoudre ; si ce n'est pas le cas, vérifier que `Song::new` re-dérive `SongConfig` (overrides vides, tracks re-assignées depuis le fichier réécrit) et que `set_hand_mapping` est bien appliqué.
- Secondaire : spam de log `[hands] top_bar: draw buttons` (171 850 lignes/frame) à nettoyer.

# Question précise
1. Le fix drag est-il `t = playback.time() + Δ` (absolu) ou `set_time(leed_in + t)` (relatif) — lequel est cohérent avec le reste du code (le waterfall utilise `time_without_lead_in + animation_offset`) ?
2. L'option B (rebuild `WaterfallRenderer::new` en place) est-elle sûre, ou faut-il passer par `NeothesiaEvent::Play` malgré la perte du mode mains ?

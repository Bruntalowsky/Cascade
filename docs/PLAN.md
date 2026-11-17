# Plan — Son pendant la navigation (scrub)
Critère de fin : en mode play ET en mode editor (mains), un drag vertical qui défille la chanson fait sonner les notes croisées par la tête de lecture (je les entends pendant le défilement) ; je relâche = silence ; la lecture normale (bouton play) reste inchangée.

- [x] 1. midi_player.rs : méthodes `play_note(channel, key, vel)` / `stop_note(channel, key)` (NoteOn/NoteOff sur le canal de la note) + `load_programs(time)` (rejoue les ProgramChange du temps pour le bon timbre) ; retirer `preview_note_on/off` (étape 1 annulée) — `cargo check -p neothesia`
- [x] 2. mod.rs : champ `scrub_active: Vec<(usize, restant)>` ; fonction `scrub_sound(this, ctx, from_t, to_t)` : notes dont `start` est croisée entre `from_t`/`to_t` → `play_note` + durée min(durée note, 150 ms) dans `scrub_active` — `cargo check -p neothesia`
- [x] 3. mod.rs `update()` : compte à rebours `scrub_active` par `delta` → `stop_note` à expiration (pas de timer dans la couche son) — `cargo check -p neothesia`
- [x] 4. `vertical_scrub` : appeler `scrub_sound` après `set_time` (mode play ET mains, fonction unique) — `cargo check -p neothesia`
- [x] 5. `taskkill` + `cargo build --release`
- [x] 6. Vérification utilisateur (STOP) — drag en mode play ET editor : les notes défilées sonnent ; relâcher = silence ; bouton play inchangé. ✅ confirmé user 17/11.

## Décisions
- Sonner les notes du fichier avec leur canal / pitch / vélocité ; recharger le ProgramChange du temps de scrub pour le bon timbre (sinon timbre = celui du début).
- Chaque note croisée sonne ~150 ms (blip) ; les notes défilées en rafale = effet « lecture rapide », distinct et lisible.
- Pas de pause supplémentaire en mode mains : la lecture reste ce qu'elle est (bouton play), le scrub ajoute le son du défilement.
- Les 2 modes partagent `vertical_scrub` → `scrub_sound` est une fonction unique (pas de code dupliqué).

## Hors périmètre
- Ajuster durée/volume du blip (150 ms) après test.
- Inclure/exclure les pistes batterie (canal 9) si le mix devient brouillon.

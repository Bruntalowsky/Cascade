# Plan — « Track Editor » + Supprimer piste
Critère de fin : la page d'accueil affiche « Track Editor » sous le gros bouton Play ; ce menu liste les pistes, et si le MIDI a plus de 2 pistes, chaque carte a un bouton « Supprimer » qui efface la piste du fichier MIDI (sauvegarde) et met à jour la liste.

## Décisions (d'après ta demande)
- « Supprimer » = suppression **définitive** des notes de la piste + ré-écriture du fichier MIDI (pas un simple mute).
- Le bouton n'apparaît que si le MIDI contient **plus de 2 pistes** (on ne descend jamais sous 2).
- Le writer ré-écrit le fichier (`.bak` + `.tmp`+rename, comme `save_hands`), puis on recharge le `Song` (config + mains reconstruites).

- [x] 1. `midi-file/src/save.rs` : méthode `MidiFile::delete_track(path, track_id)` — ré-écrit le fichier en supprimant les NoteOn/NoteOff de la piste visée (réutilise la lecture/réécriture de `save_hands`) + test roundtrip (cargo test -p midi-file)
- [x] 2. `neothesia/src/song.rs` : `Song::remove_track(track_id) -> bool` — appelle `delete_track` puis recharger `Song::new` (supprimer l'ancien code dupliqué de rechargement à cet endroit) (cargo check -p neothesia)
- [x] 3. `neothesia/src/scene/menu_scene/tracks.rs` : `TrackCardEvent::Delete` + bouton « Supprimer » (visible seulement si le MIDI a >2 pistes) + traitement dans `tracks_page_ui` (après suppression, interrompre l'itération pour éviter les indices décalés) (cargo check -p neothesia)
- [x] 4. `neothesia/src/locals.rs` : ajouter `track_editor()` (EN « Track Editor » / PL « Edytor ścieżek ») et `delete()` ; supprimer l'ancien appel `locals::menu::practice()` (cargo check -p neothesia)
- [x] 5. `neothesia/src/scene/menu_scene/mod.rs` (`main_page_ui`) : renommer le bouton en « Track Editor » et le **déplacer sous le gros bouton Play** (ordre final : Select File → Play → Track Editor → Settings → Exit) (cargo check -p neothesia)
- [ ] 6. Build release (`cargo build --release -p neothesia`) + copie `Release/neothesia.exe` + commit + mise à jour `docs/CARTE.md`
- [ ] 7. Vérification utilisateur (STOP) — voir ci-dessous

## Hors périmètre
- Metronome (abandonné, à reprendre plus tard).
- Réaffectation des mains après suppression (la 1ʳᵉ/2ᵉ piste reste Right/Left automatiquement via `Song::new`).

## Étape 7 — ce que tu dois constater
1. Page d'accueil : bouton « Track Editor » **sous** le gros Play.
2. Menu Track Editor : les cartes de pistes ; un MIDI à >2 pistes affiche un bouton « Supprimer » par carte.
3. Cliquer « Supprimer » : la piste disparaît de la liste, le fichier `.mid` est ré-écrit (un `.bak` de la 1ʳᵉ sauvegarde existe), et le rechargement ne casse ni les mains ni la lecture.
4. Un MIDI à ≤2 pistes : pas de bouton « Supprimer ».

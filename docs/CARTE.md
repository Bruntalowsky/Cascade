# CARTE — Neothesia

## Tâche en cours
- Objectif : mains par piste musicale + auto-save fiable.
- Fichiers : midi-file/src/{file.rs, save.rs} · neothesia/src/song.rs · neothesia/src/scene/playing_scene/mod.rs
- Reste : a-d ✓ (cargo check OK) · build --release + test user (FF7, Skyfall, Geralt)
- a) hover : quad poussé chaque frame, log `[hands] hover: {idx}` seulement au changement.
- b) save.rs : `X.mid.bak` si absent (1ʳᵉ sauvegarde), écriture `X.mid.tmp` puis `fs::rename` (remplace la cible sous Windows ; `rename_replace` n'existe pas en std stable).
- c) `musical_track_ids()` exclut les pistes batterie-seule (`has_drums && !has_other_than_drums`) ; `SongConfig::new(&MidiFile)` unique source de vérité.
- d) `save_hands(ctx)` : après OK, `MidiFile::new(src)` → `Song::new` (overrides vides) → `NeothesiaEvent::Play` (main.rs L148 reconstruit scène/clavier/waterfall). Appelé via `close_hands_separator(this, ctx)` (bouton + Échap).

## Règles mains (en vigueur, 17/11)
- Piste musicale = piste avec ≥1 note, ordre du fichier : `MidiFile::musical_track_ids()` (file.rs).
- 1ʳᵉ musicale = Right, 2ᵉ = Left, autres = Both (non assigné → couleur par piste). `SongConfig::new` (song.rs).
- Couleurs (config/model.rs) : Left bleu (93,188,255), Right violet (199,106,249), Both vert (51,255,102). `Hand::color() -> &'static ColorSchemaV1`.
- Overrides : `SongConfig.hand_overrides: HashMap<usize, Hand>`, clé = index NoteList (trié par start). Clic G = flip, clic D = jump.
- Save (sortie du mode édition, bouton ou Échap) : Right → musical[0] (sinon 0), Left → musical[1] (sinon max+1), Both → max+1 (≥2 pistes) ou max+2.

## Fichiers clés
- midi-file/src/save.rs — `MidiFile::save_hands(path, target)` : relit la source, apparie on/off, déplace vers la piste cible, `Smf::write_std`.
- midi-file/src/file.rs — `MidiFile { path, format, tracks… }`, `musical_track_ids()`.
- neothesia/src/song.rs — `SongConfig`, `TrackConfig.hand`.
- playing_scene/mod.rs — `apply_hands_separator`, `save_hands`, `hands_mode_note_rect`, `update_hands_mode_hover`, bloc mode mains dans `window_event`.
- playing_scene/top_bar/mod.rs — toggle mode mains, `close_hands_separator` (appelle `save_hands` avant de désactiver).
- neothesia-core/src/render/waterfall/mod.rs — `set_hand_mapping`, `build()` (filtre `channel != 9`), `NoteList::get/iter` (`inner` est pub(crate)).

## Faits vérifiés
- `quad_renderer_fg.clear()` en début d'`update()` : pousser les quads à CHAQUE frame.
- Math écran : keyboard_y = H − H/5 ; h = max(duration, 0.1)·|speed| ; speed = animation_speed / scale_factor ; time = player.time_without_lead_in() + animation_offset.
- Jump : `player.set_time(start)` + `keyboard.reset_notes()`.
- midly 0.5.3 : `Smf::parse` emprunte le buffer (garder `data` vivant) ; delta = newtype (`.as_int()`) ; `TrackEventKind` a 5 variantes dont `Escape` ; Format SingleTrack + >1 piste = invalide → passer en `Parallel` avant `write_std`.
- Fichiers de référence : Skyfall et Pokemon = 2 pistes bien configurées (ch.0) ; Geralt = 1 piste ; FF7 = mélodie sur track 1, track 0 vide.

## Outils
- `cargo check -p neothesia` uniquement (--workspace échoue : ffmpeg-sys-next hors-ligne).
- cargo dans ~/.cargo/bin (hors PATH) ; git hors PATH.
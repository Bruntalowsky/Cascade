# Problème
Le bouton métronome du mode lecture (icône Metro.png, barre du haut) est censé claquoter en rythme (fort sur le temps fort, faible sur les autres). Au clic, le processus Neothesia meurt **silencieusement** : aucun panic/error/fault dans le log, `tasklist` montre le processus mort. Le clic est bien capté et les clicks émis (log : `cycle -> level=33`, `click key=76 vel=22`, `cycle -> level=66`, `click key=80 vel=66`), le crash survient après ~7 clicks. Les blips de scrub (canal 0, même API `play_note`/`stop_note`) ne crashent jamais.

# Étape du plan
Étape 6 du plan Métronome (docs/PLAN.md) : « Vérification utilisateur (STOP) » — bloquée par le crash.

# Ce qui a été essayé
- Diagnostic clic « inopérent » → résolu : le log prouve clic capté + clicks émis.
- Métronome sur **canal 9 (drums)** : NoteOn/NoteOff clés 80/76, vel = niveau → crash silencieux après ~7 clicks.
- Dernier état sur disque (diff.patch non committé) : métronome déplacé sur **canal 0**, logs de diagnostic retirés → **à re-tester** (c'est l'état des fichiers copiés ici).

# Hypothèses
- Crash dans oxisynth (100 % Rust, pas de FFI) sur le thread audio : Access Violation / out-of-bounds dans le pool de voix, déclenché par NoteOn/NoteOff sur le **canal 9 « drums »** sans ProgramChange.
- `src/core/midi.rs` (oxi) : `noteon` renvoie `Err(ChannelHasNoPreset)` si preset None (géré par `.ok()`), mais `inner_noteon` fait `channel.preset().unwrap()` — et le preset du canal 9 est résolu via `font_bank.find_preset(128, program_id)` (bank 128) seulement si `drums_channel_active`. Si le preset est présent mais sans zone couvrant key 76/80 au vel faible → comportement à vérifier dans `voice_pool`.
- `src/core/voice_pool/mod.rs` : `release_voice_on_same_note` / `free_voice_by_kill` / `noteid_add` suspects si le canal n'a pas de voix/preset valide.
- Moins probable : `speed_multiplier()==0` → tick infini (défendu par re-sync `while`), ou rafale de NoteOn sans NoteOff.

# Question précise
Pourquoi un NoteOn/NoteOff sur le canal 9 sans ProgramChange fait crasher (sans panic visible) le thread audio d'oxisynth, et quelle séquence d'événements du côté appelant (ProgramChange d'abord ? autre canal ?) évite le crash tout en gardant un son de click distinct ?

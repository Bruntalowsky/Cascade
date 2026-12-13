![Neothesia Baner](https://github.com/user-attachments/assets/383438e5-80cd-49d2-af30-85afe5d79c6b)


# Cascade

Cascade is a cross-platform MIDI visualizer build in Rust.
It helps people to quickly learn how to play piano.
It takes music notes from a MIDI file as an input and displays them as colorful falling blocks on a virtual piano.

Opensource Synthesia was abandoned in favour of [closed source commercial project](https://www.synthesiagame.com/)  
The goal of this project is to bring Opensource Synthesia back to life, and make it look and work as good (or even better) than commercial Synthesia.

## Evolution of this fork

Features added on top of Neothesia since the fork:

- **Hands mode** — draggable left/right split over the waterfall, per-hand colors, and a trigger line offset in edit mode
- **Sections & loops** — mark sections (snapped to measures), loop a section, and save sections alongside the `.mid` file
- **Chord detection** — chord identifier plus a per-measure deduced chord overlay with the current chord highlighted
- **Track editor** — track selection, per-track player mode (auto play / play along), and track deletion with a confirmation popup
- **Tablet & touch** — full touch interface (large buttons, double-tap, drag navigation) and a GPU backend selector for tablet drivers
- **Quality of life** — tempo/BPM control, scrubbing with sound feedback, and per-track mute


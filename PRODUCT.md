# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Stack
Tauri 2 desktop shell (web UI wrapped natively), Rust for MIDI, audio, MIDI files, scoring and storage; Svelte 5 + TypeScript + Canvas for the UI. Chosen by the user.

## Users
Adult beginners starting from zero or nearly so, practising alone at home at a desk, with a small MIDI controller next to the computer or only the computer keyboard. Their job: play recognisable songs soon, and understand what they are playing.

## Product Purpose
Open Keys teaches piano by playing: songs graded by difficulty, theory lessons answered on the keys, concrete tips after each take, and the user's own MIDI files as practice material. Success means a beginner finishes a session knowing exactly what to repeat and why.

## Positioning
Every tip is computed from the take just played (bar, note, hand, early or late in milliseconds) and turns into a practice loop with one action. Any MIDI file becomes a practice song.

## Operating Context
Desktop window beside or behind the instrument; hands on keys, eyes glancing up from about arm's length. Short sessions. The reference controller is the Arturia MiniLab 3: 25 slim keys, 8 pads, velocity; pads transmit on MIDI channel 10 by default. Any class-compliant MIDI keyboard must work, and the computer keyboard is a complete fallback.

## Capabilities and Constraints
- Perceptible latency between key press and sound is a product failure; the path from MIDI input to synth stays in Rust and never passes through the UI.
- Songs wider than the connected keyboard must be transposable or have a hand played by the app.
- Works offline, no account. Internet is used only when the user downloads a piece from the curated Mutopia Project list.
- Downloaded pieces show composer and licence.
- Interface in Spanish and English; note names in Do Re Mi or C D E.
- Out of the MVP: accounts, cloud, microphone input, staff-notation editor, mobile, licensed commercial songs.

## Brand Commitments
Name: Open Keys. Melodics (melodics.com) is a reference for the practice mechanism and craft bar, not for the look.

## Evidence on Hand
No testimonials, users or metrics exist; none may be shown. Bundled songs must be public-domain compositions arranged for this project.

## Product Principles
1. Sound first: nothing sits between the finger and the note.
2. Theory is played, not read: each lesson step ends on the keys.
3. A tip names the bar, the note and the remedy, or it is not shown.
4. The smallest keyboard is enough to begin.

## Accessibility & Inclusion
Correct, early, late and missed must not be distinguished by colour alone. Full keyboard navigation, reduced motion respected.

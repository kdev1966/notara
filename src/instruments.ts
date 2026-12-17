/**
 * Les sons du piano de référence (ORLA Stage-Starter), dans l'ordre des program change.
 * Il joue les program change 0 à 18, avec les noms General MIDI, et reste muet au-delà
 * (vérifié à l'écoute le 2026-12-17). Doit rester accordé à `PROGRAM_MAX` côté Rust.
 */
export const PIANO_SOUNDS: readonly string[] = [
  "Acoustic Grand Piano",
  "Bright Acoustic Piano",
  "Electric Grand Piano",
  "Honky-tonk Piano",
  "Electric Piano 1",
  "Electric Piano 2",
  "Harpsichord",
  "Clavinet",
  "Celesta",
  "Glockenspiel",
  "Music Box",
  "Vibraphone",
  "Marimba",
  "Xylophone",
  "Tubular Bells",
  "Dulcimer",
  "Drawbar Organ",
  "Percussive Organ",
  "Rock Organ",
];

export function instrumentName(program: number): string {
  return PIANO_SOUNDS[program] ?? `Son ${program + 1}`;
}

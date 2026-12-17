/** Géométrie d'un clavier de piano de 88 touches (La0 = 21 à Do8 = 108). */

export const LOWEST_KEY = 21;
export const HIGHEST_KEY = 108;

const NAMES = ["Do", "Do♯", "Ré", "Ré♯", "Mi", "Fa", "Fa♯", "Sol", "Sol♯", "La", "La♯", "Si"];
const BLACK = new Set([1, 3, 6, 8, 10]);

export const WHITE_WIDTH = 10;
export const WHITE_HEIGHT = 60;
export const BLACK_WIDTH = 6;
export const BLACK_HEIGHT = 38;

export interface KeyShape {
  midi: number;
  name: string;
  black: boolean;
  x: number;
}

export function isBlack(midi: number): boolean {
  return BLACK.has(midi % 12);
}

/** Nom français d'une note MIDI, octave comprise (60 = Do4). */
export function noteName(midi: number): string {
  return `${NAMES[midi % 12]}${Math.floor(midi / 12) - 1}`;
}

/** Les touches, blanches d'abord puis noires (pour que les noires se dessinent par-dessus). */
export function keyLayout(): { keys: KeyShape[]; width: number } {
  const white: KeyShape[] = [];
  const black: KeyShape[] = [];
  let whiteIndex = 0;
  for (let midi = LOWEST_KEY; midi <= HIGHEST_KEY; midi++) {
    if (isBlack(midi)) {
      black.push({
        midi,
        name: noteName(midi),
        black: true,
        x: whiteIndex * WHITE_WIDTH - BLACK_WIDTH / 2,
      });
    } else {
      white.push({ midi, name: noteName(midi), black: false, x: whiteIndex * WHITE_WIDTH });
      whiteIndex++;
    }
  }
  return { keys: [...white, ...black], width: whiteIndex * WHITE_WIDTH };
}

/** Touches enfoncées : combien de notes tiennent chaque touche (plusieurs canaux possibles). */
export type HeldKeys = ReadonlyMap<number, number>;

export function pressKey(held: HeldKeys, key: number, on: boolean): HeldKeys {
  const next = new Map(held);
  const count = (next.get(key) ?? 0) + (on ? 1 : -1);
  if (count > 0) next.set(key, count);
  else next.delete(key);
  return next;
}

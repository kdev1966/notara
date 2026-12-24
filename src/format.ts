/** Mise en forme des réglages d'un morceau, la même dans la liste et dans le lecteur. */

/** Une transposition : « 0 demi-ton », « +1 demi-ton », « -3 demi-tons ». */
export function formatTranspose(semitones: number): string {
  const sign = semitones > 0 ? "+" : "";
  return `${sign}${semitones} demi-ton${Math.abs(semitones) > 1 ? "s" : ""}`;
}

import { invoke } from "@tauri-apps/api/core";

export interface Song {
  id: number;
  title: string;
  fileName: string;
  /** Instrument : program change (0 à 18, les sons du piano). */
  program: number;
  /** Vitesse en pour cent du tempo d'origine. */
  speedPercent: number;
  /** Hauteur : transposition en demi-tons. */
  transpose: number;
  durationMs: number;
}

export interface SongSettings {
  program: number;
  speedPercent: number;
  transpose: number;
}

export const SPEED_MIN = 25;
export const SPEED_MAX = 200;
export const TRANSPOSE_MIN = -24;
export const TRANSPOSE_MAX = 24;

export const listSongs = () => invoke<Song[]>("list_songs");
export const addSongs = (paths: string[]) => invoke<AddReport>("add_songs", { paths });
export const updateSongSettings = (id: number, settings: SongSettings) =>
  invoke<Song>("update_song_settings", { id, settings });
export const removeSong = (id: number) => invoke<void>("remove_song", { id });

/** Les erreurs de Tauri arrivent comme des chaînes. */
export function errorText(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

export type PlaybackEvent =
  | { kind: "note"; key: number; on: boolean }
  | { kind: "ended"; stopped: boolean; error: string | null };

export const listMidiOutputs = () => invoke<string[]>("list_midi_outputs");
export const playSong = (id: number, output: string) => invoke<void>("play_song", { id, output });
export const stopPlayback = () => invoke<void>("stop_playback");

/** Un fichier refusé : [nom, raison]. */
export type Refused = [string, string];

export interface AddReport {
  /** La bibliothèque à jour, avec les fichiers acceptés. */
  songs: Song[];
  failed: Refused[];
}

/** Les fichiers refusés, un par ligne. */
export function refusedText(failed: Refused[]): string {
  return failed.map(([name, why]) => `${name} : ${why}`).join("\n");
}

export interface ImportReport {
  folder: string;
  added: number;
  alreadyThere: number;
  failed: Refused[];
}

export const importOrgue = () => invoke<ImportReport>("import_orgue");

/** Le compte rendu d'un import, en une phrase. */
export function importSummary(report: ImportReport): string {
  const parts = [
    `${report.added} pièce${report.added > 1 ? "s" : ""} importée${report.added > 1 ? "s" : ""} avec le son de piano`,
  ];
  if (report.alreadyThere > 0) parts.push(`${report.alreadyThere} déjà dans la bibliothèque`);
  if (report.failed.length > 0) parts.push(`${report.failed.length} illisible${report.failed.length > 1 ? "s" : ""}`);
  return `${parts.join(", ")} (${report.folder}).`;
}

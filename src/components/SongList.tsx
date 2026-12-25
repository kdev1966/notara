import { memo } from "react";
import {
  Song,
  SongSettings,
  SPEED_MAX,
  SPEED_MIN,
  TRANSPOSE_MAX,
  TRANSPOSE_MIN,
} from "../api";
import { formatTranspose } from "../format";
import { PIANO_SOUNDS } from "../instruments";

interface Props {
  songs: Song[];
  selectedId: number | null;
  /** Le morceau joué : ses réglages sont appliqués au départ, donc bloqués jusqu'à la fin. */
  playingId: number | null;
  onSelect: (id: number) => void;
  onSettings: (id: number, settings: SongSettings) => void;
  onRemove: (id: number) => void;
}

const SPEEDS = Array.from(
  { length: (SPEED_MAX - SPEED_MIN) / 5 + 1 },
  (_, index) => SPEED_MIN + index * 5,
);
const TRANSPOSES = Array.from(
  { length: TRANSPOSE_MAX - TRANSPOSE_MIN + 1 },
  (_, index) => TRANSPOSE_MIN + index,
);

export function formatDuration(ms: number): string {
  const seconds = Math.round(ms / 1000);
  return `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, "0")}`;
}

export const SongList = memo(function SongList({
  songs,
  selectedId,
  playingId,
  onSelect,
  onSettings,
  onRemove,
}: Props) {
  if (songs.length === 0) {
    return (
      <p className="empty">
        La bibliothèque est vide. Ajoutez des fichiers .mid ou importez le dossier Orgue.
      </p>
    );
  }

  return (
    <table className="songs">
      <thead>
        <tr>
          <th>Morceau</th>
          <th>Durée</th>
          <th>Instrument</th>
          <th>Vitesse</th>
          <th>Hauteur</th>
          <th aria-label="Actions" />
        </tr>
      </thead>
      <tbody>
        {songs.map((song) => {
          const settings: SongSettings = {
            program: song.program,
            speedPercent: song.speedPercent,
            transpose: song.transpose,
          };
          const change = (patch: Partial<SongSettings>) =>
            onSettings(song.id, { ...settings, ...patch });
          const locked = song.id === playingId;
          const lockedHint = locked ? "Arrêtez la lecture pour changer ce réglage." : undefined;
          return (
            <tr
              key={song.id}
              className={song.id === selectedId ? "selected" : undefined}
              onClick={() => onSelect(song.id)}
              aria-selected={song.id === selectedId}
            >
              <td className="title">{song.title}</td>
              <td>{formatDuration(song.durationMs)}</td>
              <td>
                <select
                  aria-label={`Instrument de ${song.title}`}
                  value={song.program}
                  disabled={locked}
                  title={lockedHint}
                  onChange={(e) => change({ program: Number(e.target.value) })}
                >
                  {PIANO_SOUNDS.map((name, program) => (
                    <option key={program} value={program}>
                      {program + 1}. {name}
                    </option>
                  ))}
                </select>
              </td>
              <td>
                <select
                  aria-label={`Vitesse de ${song.title}`}
                  value={song.speedPercent}
                  disabled={locked}
                  title={lockedHint}
                  onChange={(e) => change({ speedPercent: Number(e.target.value) })}
                >
                  {SPEEDS.map((speed) => (
                    <option key={speed} value={speed}>
                      {speed} %
                    </option>
                  ))}
                </select>
              </td>
              <td>
                <select
                  aria-label={`Hauteur de ${song.title}`}
                  value={song.transpose}
                  disabled={locked}
                  title={lockedHint}
                  onChange={(e) => change({ transpose: Number(e.target.value) })}
                >
                  {TRANSPOSES.map((semitones) => (
                    <option key={semitones} value={semitones}>
                      {formatTranspose(semitones)}
                    </option>
                  ))}
                </select>
              </td>
              <td>
                <button
                  type="button"
                  className="link"
                  onClick={(e) => {
                    e.stopPropagation();
                    onRemove(song.id);
                  }}
                >
                  Retirer
                </button>
              </td>
            </tr>
          );
        })}
      </tbody>
    </table>
  );
});

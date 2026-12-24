import { formatTranspose } from "../format";
import { instrumentName } from "../instruments";
import type { Song } from "../api";

interface Props {
  outputs: string[];
  output: string;
  onOutput: (name: string) => void;
  onRefreshOutputs: () => void;
  song: Song | null;
  playing: boolean;
  onPlay: () => void;
  onStop: () => void;
}

export function PlayerBar({
  outputs,
  output,
  onOutput,
  onRefreshOutputs,
  song,
  playing,
  onPlay,
  onStop,
}: Props) {
  return (
    <div className="player">
      <label className="output">
        Sortie MIDI
        <select
          aria-label="Sortie MIDI"
          value={output}
          onChange={(e) => onOutput(e.target.value)}
          disabled={playing}
        >
          {outputs.length === 0 && <option value="">Aucun piano branché</option>}
          {outputs.map((name) => (
            <option key={name} value={name}>
              {name}
            </option>
          ))}
        </select>
        <button type="button" className="link" onClick={onRefreshOutputs} disabled={playing}>
          Actualiser
        </button>
      </label>

      <div className="now">
        {song ? (
          <>
            <strong>{song.title}</strong>
            <span>
              {instrumentName(song.program)} · {song.speedPercent} % ·{" "}
              {formatTranspose(song.transpose)}
            </span>
          </>
        ) : (
          <span className="hint">Choisissez un morceau dans la liste.</span>
        )}
      </div>

      {playing ? (
        <button type="button" className="primary" onClick={onStop}>
          ■ Arrêter
        </button>
      ) : (
        <button type="button" className="primary" onClick={onPlay} disabled={!song || !output}>
          ▶ Jouer
        </button>
      )}
    </div>
  );
}

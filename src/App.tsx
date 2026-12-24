import { useCallback, useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { open } from "@tauri-apps/plugin-dialog";
import {
  addSongs,
  errorText,
  importOrgue,
  importSummary,
  listMidiOutputs,
  listSongs,
  PlaybackEvent,
  playSong,
  removeSong,
  Song,
  SongSettings,
  stopPlayback,
  updateSongSettings,
} from "./api";
import { Keyboard } from "./components/Keyboard";
import { PlayerBar } from "./components/PlayerBar";
import { HeldKeys, pressKey } from "./keyboard";
import { SongList } from "./components/SongList";
import "./App.css";

function App() {
  const [songs, setSongs] = useState<Song[]>([]);
  const [selectedId, setSelectedId] = useState<number | null>(null);
  const [outputs, setOutputs] = useState<string[]>([]);
  const [output, setOutput] = useState("");
  const [playingId, setPlayingId] = useState<number | null>(null);
  const [held, setHeld] = useState<HeldKeys>(new Map());
  const [error, setError] = useState<string | null>(null);
  const [info, setInfo] = useState<string | null>(null);

  const run = useCallback(async (action: () => Promise<void>) => {
    setError(null);
    setInfo(null);
    try {
      await action();
    } catch (e) {
      setError(errorText(e));
    }
  }, []);

  const refreshOutputs = useCallback(
    () =>
      run(async () => {
        const names = await listMidiOutputs();
        setOutputs(names);
        setOutput((current) => (names.includes(current) ? current : (names[0] ?? "")));
      }),
    [run],
  );

  useEffect(() => {
    run(async () => setSongs(await listSongs()));
    refreshOutputs();
  }, [run, refreshOutputs]);

  useEffect(() => {
    const unlisten = listen<PlaybackEvent>("playback", ({ payload }) => {
      if (payload.kind === "note") {
        setHeld((current) => pressKey(current, payload.key, payload.on));
      } else {
        setPlayingId(null);
        setHeld(new Map());
        if (payload.error) setError(`Lecture interrompue : ${payload.error}`);
      }
    });
    return () => {
      unlisten.then((stop) => stop());
    };
  }, []);

  const playing = playingId !== null;
  const selected = songs.find((song) => song.id === selectedId) ?? null;
  // Pendant la lecture, la barre montre le morceau joué, même si on en choisit un autre.
  const current = songs.find((song) => song.id === playingId) ?? selected;

  const addFiles = () =>
    run(async () => {
      const picked = await open({
        multiple: true,
        filters: [{ name: "Fichiers MIDI", extensions: ["mid", "midi"] }],
      });
      if (!picked) return;
      try {
        setSongs(await addSongs(Array.isArray(picked) ? picked : [picked]));
      } catch (e) {
        // Un fichier refusé n'empêche pas les autres d'être ajoutés : on les montre.
        setSongs(await listSongs());
        throw e;
      }
    });

  const importFolder = () =>
    run(async () => {
      const report = await importOrgue();
      setSongs(await listSongs());
      setInfo(importSummary(report));
      if (report.failed.length > 0) {
        setError(report.failed.map(([name, why]) => `${name} : ${why}`).join("\n"));
      }
    });

  // Stables pendant la lecture, pour que la liste ne soit pas redessinée à chaque note.
  const changeSettings = useCallback(
    (id: number, settings: SongSettings) =>
      run(async () => {
        const updated = await updateSongSettings(id, settings);
        setSongs((all) => all.map((song) => (song.id === id ? updated : song)));
      }),
    [run],
  );

  const remove = useCallback(
    (id: number) =>
      run(async () => {
        if (id === playingId) {
          await stopPlayback();
          setPlayingId(null);
          setHeld(new Map());
        }
        await removeSong(id);
        setSongs((all) => all.filter((song) => song.id !== id));
        setSelectedId((current) => (current === id ? null : current));
      }),
    [run, playingId],
  );

  const play = () =>
    run(async () => {
      if (!selected || !output) return;
      setHeld(new Map());
      // Avant l'appel : la fin d'une lecture très courte peut arriver avant sa réponse.
      setPlayingId(selected.id);
      try {
        await playSong(selected.id, output);
      } catch (e) {
        setPlayingId(null);
        throw e;
      }
    });

  const stop = () =>
    run(async () => {
      await stopPlayback();
      setPlayingId(null);
      setHeld(new Map());
    });

  return (
    <main className="app">
      <header className="top">
        <h1>Notara</h1>
        <div className="actions">
          <button type="button" onClick={importFolder} disabled={playing}>
            Importer ~/Music/Orgue
          </button>
          <button type="button" onClick={addFiles} disabled={playing}>
            Ajouter des morceaux…
          </button>
        </div>
      </header>

      <PlayerBar
        outputs={outputs}
        output={output}
        onOutput={setOutput}
        onRefreshOutputs={refreshOutputs}
        song={current}
        playing={playing}
        onPlay={play}
        onStop={stop}
      />

      <Keyboard held={held} />

      {info && (
        <p className="info" role="status">
          {info}
        </p>
      )}
      {error && (
        <p className="error" role="alert">
          {error}
        </p>
      )}

      <section aria-label="Bibliothèque">
        <SongList
          songs={songs}
          selectedId={selectedId}
          onSelect={setSelectedId}
          onSettings={changeSettings}
          onRemove={remove}
        />
      </section>
    </main>
  );
}

export default App;

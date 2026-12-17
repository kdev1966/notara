import { useCallback, useEffect, useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import {
  addSongs,
  errorText,
  listSongs,
  removeSong,
  Song,
  SongSettings,
  updateSongSettings,
} from "./api";
import { SongList } from "./components/SongList";
import "./App.css";

function App() {
  const [songs, setSongs] = useState<Song[]>([]);
  const [selectedId, setSelectedId] = useState<number | null>(null);
  const [error, setError] = useState<string | null>(null);

  const run = useCallback(async (action: () => Promise<void>) => {
    setError(null);
    try {
      await action();
    } catch (e) {
      setError(errorText(e));
    }
  }, []);

  useEffect(() => {
    run(async () => setSongs(await listSongs()));
  }, [run]);

  const addFiles = () =>
    run(async () => {
      const picked = await open({
        multiple: true,
        filters: [{ name: "Fichiers MIDI", extensions: ["mid", "midi"] }],
      });
      if (!picked) return;
      setSongs(await addSongs(Array.isArray(picked) ? picked : [picked]));
    });

  const changeSettings = (id: number, settings: SongSettings) =>
    run(async () => {
      const updated = await updateSongSettings(id, settings);
      setSongs((all) => all.map((song) => (song.id === id ? updated : song)));
    });

  const remove = (id: number) =>
    run(async () => {
      await removeSong(id);
      setSongs((all) => all.filter((song) => song.id !== id));
      setSelectedId((current) => (current === id ? null : current));
    });

  return (
    <main className="app">
      <header className="top">
        <h1>Notara</h1>
        <div className="actions">
          <button type="button" onClick={addFiles}>
            Ajouter des morceaux…
          </button>
        </div>
      </header>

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

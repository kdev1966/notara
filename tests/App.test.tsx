import { act, cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Song } from "../src/api";
import * as tauri from "./tauri";

vi.mock("@tauri-apps/api/core", () => ({ invoke: tauri.invoke }));
vi.mock("@tauri-apps/api/event", () => ({ listen: tauri.listen }));
vi.mock("@tauri-apps/plugin-dialog", () => ({ open: tauri.open }));

import App from "../src/App";

const rast: Song = {
  id: 1,
  title: "Maqâm Rast (gamme)",
  fileName: "1.mid",
  program: 16,
  speedPercent: 100,
  transpose: 0,
  durationMs: 4000,
};
const jacques: Song = {
  ...rast,
  id: 2,
  title: "Frère Jacques",
  program: 0,
  speedPercent: 75,
  transpose: -2,
  durationMs: 65000,
};

function setup(songs: Song[], outputs: string[] = ["ORLA Stage-Starter"]) {
  tauri.handlers.list_songs = () => songs;
  tauri.handlers.list_midi_outputs = () => outputs;
  return render(<App />);
}

beforeEach(() => tauri.reset());
afterEach(cleanup);

describe("Bibliothèque", () => {
  it("affiche les morceaux avec leurs réglages propres", async () => {
    setup([rast, jacques]);
    expect(await screen.findByText("Maqâm Rast (gamme)")).toBeInTheDocument();
    expect(screen.getByLabelText("Instrument de Maqâm Rast (gamme)")).toHaveValue("16");
    expect(screen.getByLabelText("Vitesse de Frère Jacques")).toHaveValue("75");
    expect(screen.getByLabelText("Hauteur de Frère Jacques")).toHaveValue("-2");
    expect(screen.getByText("1:05")).toBeInTheDocument();
  });

  it("enregistre un changement d'instrument pour ce seul morceau", async () => {
    setup([rast]);
    tauri.handlers.update_song_settings = ({ settings }) => ({ ...rast, ...(settings as object) });
    const select = await screen.findByLabelText("Instrument de Maqâm Rast (gamme)");
    fireEvent.change(select, { target: { value: "4" } });
    await waitFor(() =>
      expect(tauri.invoke).toHaveBeenCalledWith("update_song_settings", {
        id: 1,
        settings: { program: 4, speedPercent: 100, transpose: 0 },
      }),
    );
    await waitFor(() => expect(select).toHaveValue("4"));
  });

  it("ne propose que les 19 sons du piano", async () => {
    setup([rast]);
    const select = await screen.findByLabelText("Instrument de Maqâm Rast (gamme)");
    expect(select.querySelectorAll("option")).toHaveLength(19);
    expect(screen.queryByText(/Church Organ/)).not.toBeInTheDocument();
    expect(screen.getByRole("option", { name: "17. Drawbar Organ" })).toBeInTheDocument();
  });

  it("enregistre la vitesse et la hauteur", async () => {
    setup([rast]);
    tauri.handlers.update_song_settings = ({ settings }) => ({ ...rast, ...(settings as object) });
    fireEvent.change(await screen.findByLabelText("Vitesse de Maqâm Rast (gamme)"), {
      target: { value: "50" },
    });
    await waitFor(() =>
      expect(screen.getByLabelText("Vitesse de Maqâm Rast (gamme)")).toHaveValue("50"),
    );
    fireEvent.change(screen.getByLabelText("Hauteur de Maqâm Rast (gamme)"), {
      target: { value: "3" },
    });
    await waitFor(() =>
      expect(tauri.invoke).toHaveBeenLastCalledWith("update_song_settings", {
        id: 1,
        settings: { program: 16, speedPercent: 50, transpose: 3 },
      }),
    );
  });

  it("ajoute les fichiers choisis dans le sélecteur", async () => {
    setup([]);
    expect(await screen.findByText(/La bibliothèque est vide/)).toBeInTheDocument();
    tauri.open.mockResolvedValueOnce(["/tmp/a.mid"]);
    tauri.handlers.add_songs = () => [rast];
    fireEvent.click(screen.getByRole("button", { name: "Ajouter des morceaux…" }));
    expect(await screen.findByText("Maqâm Rast (gamme)")).toBeInTheDocument();
    expect(tauri.invoke).toHaveBeenCalledWith("add_songs", { paths: ["/tmp/a.mid"] });
  });

  it("montre l'erreur renvoyée par le cœur", async () => {
    setup([]);
    await screen.findByText(/La bibliothèque est vide/);
    tauri.open.mockResolvedValueOnce(["/tmp/faux.mid"]);
    tauri.handlers.add_songs = () => {
      throw "fichier MIDI illisible : invalid header";
    };
    fireEvent.click(screen.getByRole("button", { name: "Ajouter des morceaux…" }));
    expect(await screen.findByRole("alert")).toHaveTextContent("fichier MIDI illisible");
  });

  it("affiche les morceaux ajoutés même quand un autre fichier est refusé", async () => {
    const songs = [rast];
    tauri.handlers.list_songs = () => [...songs];
    tauri.handlers.list_midi_outputs = () => [];
    render(<App />);
    await screen.findByText("Maqâm Rast (gamme)");
    tauri.open.mockResolvedValueOnce(["/tmp/b.mid", "/tmp/faux.mid"]);
    tauri.handlers.add_songs = () => {
      songs.push(jacques);
      throw "fichier MIDI illisible : invalid header";
    };
    fireEvent.click(screen.getByRole("button", { name: "Ajouter des morceaux…" }));
    expect(await screen.findByRole("alert")).toHaveTextContent("fichier MIDI illisible");
    expect(screen.getByText("Frère Jacques")).toBeInTheDocument();
  });

  it("retire un morceau", async () => {
    setup([rast]);
    tauri.handlers.remove_song = () => undefined;
    await screen.findByText("Maqâm Rast (gamme)");
    fireEvent.click(screen.getByRole("button", { name: "Retirer" }));
    expect(await screen.findByText(/La bibliothèque est vide/)).toBeInTheDocument();
    expect(tauri.invoke).toHaveBeenCalledWith("remove_song", { id: 1 });
  });
});

describe("Lecture", () => {
  it("joue le morceau choisi vers le piano choisi, puis revient à l'arrêt à la fin", async () => {
    setup([rast, jacques], ["IAC Bus 1", "ORLA Stage-Starter"]);
    tauri.handlers.play_song = () => undefined;
    const play = await screen.findByRole("button", { name: "▶ Jouer" });
    expect(play).toBeDisabled();

    fireEvent.change(await screen.findByLabelText("Sortie MIDI"), {
      target: { value: "ORLA Stage-Starter" },
    });
    fireEvent.click(screen.getByText("Maqâm Rast (gamme)"));
    expect(screen.getByText(/Drawbar Organ · 100 %/)).toBeInTheDocument();
    fireEvent.click(play);
    await waitFor(() =>
      expect(tauri.invoke).toHaveBeenCalledWith("play_song", {
        id: 1,
        output: "ORLA Stage-Starter",
      }),
    );
    expect(await screen.findByRole("button", { name: "■ Arrêter" })).toBeInTheDocument();

    act(() => tauri.emit({ kind: "ended", stopped: false, error: null }));
    expect(await screen.findByRole("button", { name: "▶ Jouer" })).toBeEnabled();
  });

  it("arrête la lecture", async () => {
    setup([rast]);
    tauri.handlers.play_song = () => undefined;
    tauri.handlers.stop_playback = () => undefined;
    fireEvent.click(await screen.findByText("Maqâm Rast (gamme)"));
    await waitFor(() => expect(screen.getByRole("button", { name: "▶ Jouer" })).toBeEnabled());
    fireEvent.click(screen.getByRole("button", { name: "▶ Jouer" }));
    fireEvent.click(await screen.findByRole("button", { name: "■ Arrêter" }));
    await waitFor(() => expect(tauri.invoke).toHaveBeenCalledWith("stop_playback"));
    expect(await screen.findByRole("button", { name: "▶ Jouer" })).toBeInTheDocument();
  });

  it("montre le morceau joué et ne le coupe pas quand on en retire un autre", async () => {
    const { container } = setup([rast, jacques]);
    tauri.handlers.play_song = () => undefined;
    tauri.handlers.stop_playback = () => undefined;
    tauri.handlers.remove_song = () => undefined;
    fireEvent.click(await screen.findByText("Maqâm Rast (gamme)"));
    await waitFor(() => expect(screen.getByRole("button", { name: "▶ Jouer" })).toBeEnabled());
    fireEvent.click(screen.getByRole("button", { name: "▶ Jouer" }));
    await screen.findByRole("button", { name: "■ Arrêter" });

    fireEvent.click(screen.getByText("Frère Jacques"));
    expect(container.querySelector(".now")).toHaveTextContent("Maqâm Rast (gamme)");
    fireEvent.click(screen.getAllByRole("button", { name: "Retirer" })[1]);
    await waitFor(() => expect(screen.queryByText("Frère Jacques")).not.toBeInTheDocument());
    expect(tauri.invoke).not.toHaveBeenCalledWith("stop_playback");

    fireEvent.click(screen.getByRole("button", { name: "Retirer" }));
    await waitFor(() => expect(tauri.invoke).toHaveBeenCalledWith("stop_playback"));
    expect(await screen.findByRole("button", { name: "▶ Jouer" })).toBeInTheDocument();
  });

  it("revient à l'arrêt quand la fin arrive avant la réponse de la commande", async () => {
    setup([rast]);
    tauri.handlers.play_song = () => tauri.emit({ kind: "ended", stopped: false, error: null });
    fireEvent.click(await screen.findByText("Maqâm Rast (gamme)"));
    await waitFor(() => expect(screen.getByRole("button", { name: "▶ Jouer" })).toBeEnabled());
    await act(async () => {
      fireEvent.click(screen.getByRole("button", { name: "▶ Jouer" }));
    });
    expect(tauri.invoke).toHaveBeenCalledWith("play_song", expect.anything());
    expect(screen.getByRole("button", { name: "▶ Jouer" })).toBeEnabled();
  });

  it("revient à l'arrêt quand la lecture ne peut pas démarrer", async () => {
    setup([rast]);
    tauri.handlers.play_song = () => {
      throw "la sortie MIDI n'est plus branchée";
    };
    fireEvent.click(await screen.findByText("Maqâm Rast (gamme)"));
    await waitFor(() => expect(screen.getByRole("button", { name: "▶ Jouer" })).toBeEnabled());
    fireEvent.click(screen.getByRole("button", { name: "▶ Jouer" }));
    expect(await screen.findByRole("alert")).toHaveTextContent("n'est plus branchée");
    expect(screen.getByRole("button", { name: "▶ Jouer" })).toBeEnabled();
  });

  it("dit quand aucun piano n'est branché", async () => {
    setup([rast], []);
    expect(await screen.findByText("Aucun piano branché")).toBeInTheDocument();
    fireEvent.click(screen.getByText("Maqâm Rast (gamme)"));
    expect(screen.getByRole("button", { name: "▶ Jouer" })).toBeDisabled();
  });

  it("signale une lecture interrompue par le piano", async () => {
    setup([rast]);
    tauri.handlers.play_song = () => undefined;
    fireEvent.click(await screen.findByText("Maqâm Rast (gamme)"));
    await waitFor(() => expect(screen.getByRole("button", { name: "▶ Jouer" })).toBeEnabled());
    fireEvent.click(screen.getByRole("button", { name: "▶ Jouer" }));
    await screen.findByRole("button", { name: "■ Arrêter" });
    act(() => tauri.emit({ kind: "ended", stopped: false, error: "piano débranché" }));
    expect(await screen.findByRole("alert")).toHaveTextContent("Lecture interrompue : piano débranché");
  });
});

describe("Clavier dessiné", () => {
  const key = (container: HTMLElement, midi: number) =>
    container.querySelector(`[data-note="${midi}"]`)!;

  async function playing() {
    const view = setup([rast]);
    tauri.handlers.play_song = () => undefined;
    fireEvent.click(await screen.findByText("Maqâm Rast (gamme)"));
    await waitFor(() => expect(screen.getByRole("button", { name: "▶ Jouer" })).toBeEnabled());
    fireEvent.click(screen.getByRole("button", { name: "▶ Jouer" }));
    await screen.findByRole("button", { name: "■ Arrêter" });
    return view.container;
  }

  it("montre les 88 touches", async () => {
    const { container } = setup([]);
    await screen.findByText(/La bibliothèque est vide/);
    expect(screen.getByRole("img", { name: "Clavier" })).toBeInTheDocument();
    expect(container.querySelectorAll("[data-note]")).toHaveLength(88);
  });

  it("allume les touches jouées et les éteint quand elles sont relâchées", async () => {
    const container = await playing();
    act(() => {
      tauri.emit({ kind: "note", key: 60, on: true });
      tauri.emit({ kind: "note", key: 63, on: true });
    });
    expect(key(container, 60)).toHaveAttribute("data-on", "true");
    expect(key(container, 63)).toHaveAttribute("data-on", "true");
    expect(key(container, 62)).toHaveAttribute("data-on", "false");
    act(() => tauri.emit({ kind: "note", key: 60, on: false }));
    expect(key(container, 60)).toHaveAttribute("data-on", "false");
    expect(key(container, 63)).toHaveAttribute("data-on", "true");
  });

  it("ne redessine pas la liste des morceaux à chaque note", async () => {
    let reads = 0;
    const counted: Song = {
      ...jacques,
      get title() {
        reads++;
        return "Frère Jacques";
      },
    };
    const { container } = setup([rast, counted]);
    tauri.handlers.play_song = () => undefined;
    fireEvent.click(await screen.findByText("Maqâm Rast (gamme)"));
    await waitFor(() => expect(screen.getByRole("button", { name: "▶ Jouer" })).toBeEnabled());
    fireEvent.click(screen.getByRole("button", { name: "▶ Jouer" }));
    await screen.findByRole("button", { name: "■ Arrêter" });
    const before = reads;
    expect(before).toBeGreaterThan(0);
    act(() => tauri.emit({ kind: "note", key: 60, on: true }));
    expect(key(container, 60)).toHaveAttribute("data-on", "true");
    expect(reads).toBe(before);
  });

  it("éteint tout à la fin du morceau", async () => {
    const container = await playing();
    act(() => tauri.emit({ kind: "note", key: 67, on: true }));
    expect(key(container, 67)).toHaveAttribute("data-on", "true");
    act(() => tauri.emit({ kind: "ended", stopped: false, error: null }));
    expect(key(container, 67)).toHaveAttribute("data-on", "false");
  });
});

describe("Import de ~/Music/Orgue", () => {
  it("importe les pièces avec le son de piano et les montre", async () => {
    setup([]);
    await screen.findByText(/La bibliothèque est vide/);
    tauri.handlers.import_orgue = () => {
      tauri.handlers.list_songs = () => [{ ...rast, program: 0 }];
      return { folder: "/Users/x/Music/Orgue", added: 17, alreadyThere: 0, failed: [] };
    };
    fireEvent.click(screen.getByRole("button", { name: "Importer ~/Music/Orgue" }));
    expect(await screen.findByRole("status")).toHaveTextContent(
      "17 pièces importées avec le son de piano (/Users/x/Music/Orgue).",
    );
    expect(await screen.findByLabelText("Instrument de Maqâm Rast (gamme)")).toHaveValue("0");
  });

  it("dit ce qui était déjà là et ce qui n'a pas pu être lu", async () => {
    setup([rast]);
    await screen.findByText("Maqâm Rast (gamme)");
    tauri.handlers.import_orgue = () => ({
      folder: "/o",
      added: 1,
      alreadyThere: 16,
      failed: [["abime.mid", "fichier MIDI illisible"]],
    });
    fireEvent.click(screen.getByRole("button", { name: "Importer ~/Music/Orgue" }));
    expect(await screen.findByRole("status")).toHaveTextContent(
      "1 pièce importée avec le son de piano, 16 déjà dans la bibliothèque, 1 illisible (/o).",
    );
    expect(screen.getByRole("alert")).toHaveTextContent("abime.mid : fichier MIDI illisible");
  });
});

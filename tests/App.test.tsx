import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Song } from "../src/api";

const invoke = vi.fn();
vi.mock("@tauri-apps/api/core", () => ({ invoke: (...args: unknown[]) => invoke(...args) }));
const open = vi.fn();
vi.mock("@tauri-apps/plugin-dialog", () => ({ open: (...args: unknown[]) => open(...args) }));

import App from "../src/App";

const rast: Song = {
  id: 1,
  title: "Maqâm Rast (gamme)",
  fileName: "1.mid",
  program: 19,
  speedPercent: 100,
  transpose: 0,
  durationMs: 4000,
};

describe("Bibliothèque", () => {
  beforeEach(() => {
    invoke.mockReset();
    open.mockReset();
  });
  afterEach(cleanup);

  it("affiche les morceaux avec leurs réglages propres", async () => {
    invoke.mockResolvedValueOnce([rast, { ...rast, id: 2, title: "Frère Jacques", program: 0, speedPercent: 75, transpose: -2, durationMs: 65000 }]);
    render(<App />);
    expect(await screen.findByText("Maqâm Rast (gamme)")).toBeInTheDocument();
    expect(screen.getByLabelText("Instrument de Maqâm Rast (gamme)")).toHaveValue("19");
    expect(screen.getByLabelText("Vitesse de Frère Jacques")).toHaveValue("75");
    expect(screen.getByLabelText("Hauteur de Frère Jacques")).toHaveValue("-2");
    expect(screen.getByText("0:04", { selector: "td" })).toBeInTheDocument();
  });

  it("enregistre un changement d'instrument pour ce seul morceau", async () => {
    invoke.mockResolvedValueOnce([rast]);
    render(<App />);
    const select = await screen.findByLabelText("Instrument de Maqâm Rast (gamme)");
    invoke.mockResolvedValueOnce({ ...rast, program: 40 });
    fireEvent.change(select, { target: { value: "40" } });
    await waitFor(() =>
      expect(invoke).toHaveBeenCalledWith("update_song_settings", {
        id: 1,
        settings: { program: 40, speedPercent: 100, transpose: 0 },
      }),
    );
    await waitFor(() => expect(select).toHaveValue("40"));
  });

  it("ajoute les fichiers choisis dans le sélecteur", async () => {
    invoke.mockResolvedValueOnce([]);
    render(<App />);
    expect(await screen.findByText(/La bibliothèque est vide/)).toBeInTheDocument();
    open.mockResolvedValueOnce(["/tmp/a.mid"]);
    invoke.mockResolvedValueOnce([rast]);
    fireEvent.click(screen.getByRole("button", { name: "Ajouter des morceaux…" }));
    expect(await screen.findByText("Maqâm Rast (gamme)")).toBeInTheDocument();
    expect(invoke).toHaveBeenCalledWith("add_songs", { paths: ["/tmp/a.mid"] });
  });

  it("montre l'erreur renvoyée par le cœur", async () => {
    invoke.mockResolvedValueOnce([]);
    render(<App />);
    await screen.findByText(/La bibliothèque est vide/);
    open.mockResolvedValueOnce(["/tmp/faux.mid"]);
    invoke.mockRejectedValueOnce("fichier MIDI illisible : invalid header");
    fireEvent.click(screen.getByRole("button", { name: "Ajouter des morceaux…" }));
    expect(await screen.findByRole("alert")).toHaveTextContent("fichier MIDI illisible");
  });

  it("retire un morceau", async () => {
    invoke.mockResolvedValueOnce([rast]);
    render(<App />);
    await screen.findByText("Maqâm Rast (gamme)");
    invoke.mockResolvedValueOnce(undefined);
    fireEvent.click(screen.getByRole("button", { name: "Retirer" }));
    expect(await screen.findByText(/La bibliothèque est vide/)).toBeInTheDocument();
    expect(invoke).toHaveBeenCalledWith("remove_song", { id: 1 });
  });
});

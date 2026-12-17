import { vi } from "vitest";
import type { PlaybackEvent } from "../src/api";

/** Faux cœur Rust : chaque commande répond par la fonction qu'on lui donne. */
export const handlers: Record<string, (args: Record<string, unknown>) => unknown> = {};
export const invoke = vi.fn(async (command: string, args: Record<string, unknown> = {}) => {
  const handler = handlers[command];
  if (!handler) throw new Error(`commande non simulée : ${command}`);
  return handler(args);
});

/** Faux événements : `emit` envoie un événement `playback` à l'interface. */
const listeners = new Set<(event: { payload: PlaybackEvent }) => void>();
export const listen = vi.fn(async (_name: string, callback: (event: { payload: PlaybackEvent }) => void) => {
  listeners.add(callback);
  return () => listeners.delete(callback);
});
export function emit(payload: PlaybackEvent) {
  listeners.forEach((callback) => callback({ payload }));
}

export const open = vi.fn();

export function reset() {
  for (const key of Object.keys(handlers)) delete handlers[key];
  invoke.mockClear();
  open.mockReset();
  listeners.clear();
}

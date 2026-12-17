import { describe, expect, it } from "vitest";
import { keyLayout, noteName, pressKey } from "../src/keyboard";

describe("clavier", () => {
  it("a 88 touches, 52 blanches et 36 noires", () => {
    const { keys } = keyLayout();
    expect(keys).toHaveLength(88);
    expect(keys.filter((k) => !k.black)).toHaveLength(52);
    expect(keys.filter((k) => k.black)).toHaveLength(36);
  });

  it("nomme les notes en français", () => {
    expect(noteName(21)).toBe("La0");
    expect(noteName(60)).toBe("Do4");
    expect(noteName(61)).toBe("Do♯4");
    expect(noteName(108)).toBe("Do8");
  });

  it("place chaque touche noire entre ses deux blanches", () => {
    const { keys } = keyLayout();
    const x = (midi: number) => keys.find((k) => k.midi === midi)!.x;
    expect(x(60)).toBeLessThan(x(61));
    expect(x(61)).toBeLessThan(x(62));
  });

  it("garde une touche allumée tant qu'une note la tient", () => {
    let held = pressKey(new Map(), 60, true);
    held = pressKey(held, 60, true);
    held = pressKey(held, 60, false);
    expect(held.has(60)).toBe(true);
    held = pressKey(held, 60, false);
    expect(held.has(60)).toBe(false);
  });

  it("ignore un relâchement sans note enfoncée", () => {
    expect(pressKey(new Map(), 64, false).size).toBe(0);
  });
});

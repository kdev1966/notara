import { describe, expect, it } from "vitest";
import { formatTranspose } from "../src/format";

describe("formatTranspose", () => {
  it.each([
    [0, "0 demi-ton"],
    [1, "+1 demi-ton"],
    [-1, "-1 demi-ton"],
    [5, "+5 demi-tons"],
    [-3, "-3 demi-tons"],
  ])("écrit %i avec son signe et accorde le mot", (semitones, text) => {
    expect(formatTranspose(semitones)).toBe(text);
  });
});

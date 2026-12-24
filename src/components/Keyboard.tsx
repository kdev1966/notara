import { useMemo } from "react";
import {
  BLACK_HEIGHT,
  BLACK_WIDTH,
  HeldKeys,
  keyLayout,
  WHITE_HEIGHT,
  WHITE_WIDTH,
} from "../keyboard";

interface Props {
  held: HeldKeys;
}

export function Keyboard({ held }: Props) {
  const { keys, width } = useMemo(keyLayout, []);
  return (
    <svg
      className="keyboard"
      viewBox={`0 0 ${width} ${WHITE_HEIGHT}`}
      role="img"
      aria-label="Clavier"
      preserveAspectRatio="none"
    >
      {keys.map((key) => {
        const on = held.has(key.midi);
        return (
          <rect
            key={key.midi}
            data-note={key.midi}
            data-on={on}
            aria-label={key.name}
            className={`key ${key.black ? "black" : "white"}${on ? " on" : ""}`}
            x={key.x}
            y={0}
            width={key.black ? BLACK_WIDTH : WHITE_WIDTH}
            height={key.black ? BLACK_HEIGHT : WHITE_HEIGHT}
            rx={key.black ? 0.8 : 1.2}
          />
        );
      })}
    </svg>
  );
}

import type { Part } from './kit/parts';

export const Footprint = ({ pads, room }: Pick<Part, 'pads' | 'room'>) => {
  const [left, bottom, right, top] = room;
  return (
    <footprint>
      {pads.map(([pin, x, y, width, height, drill]) =>
        drill === undefined ? (
          <smtpad
            key={pin}
            portHints={[`pin${pin}`]}
            shape="rect"
            width={width}
            height={height}
            pcbX={x}
            pcbY={y}
          />
        ) : (
          <platedhole
            key={pin}
            portHints={[`pin${pin}`]}
            shape="circular_hole_with_rect_pad"
            holeDiameter={drill}
            rectPadWidth={width}
            rectPadHeight={height}
            pcbX={x}
            pcbY={y}
          />
        ),
      )}
      <courtyardrect
        width={right - left}
        height={top - bottom}
        pcbX={(left + right) / 2}
        pcbY={(bottom + top) / 2}
      />
    </footprint>
  );
};
export const labelsOf = (pins: readonly string[]) =>
  Object.fromEntries(pins.map((name, i) => [`pin${String(i + 1)}`, name]));

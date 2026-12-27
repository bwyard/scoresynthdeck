import { BLOCKS, HOLES, LAYERS, SIZE } from './audio/converter';
import { Footprint, labelsOf } from './footprint';
import type { Item } from './kit/item';

/** Where the supplies come from and which contacts need one, so that KiCad can tell when a chip gets none. */
const GIVES = [
  'F1 B',
  'U7 OUT',
  'U8 OUT',
  'U9 OUT',
  'U10 OUT_PLUS',
  'U10 OUT_MINUS',
  'J3 V5_PLUG_1',
];
const NEEDS_POWER = /^U[0-9]+ (VIN|IN|.*VDD|VPLUS|VMINUS)$/;
const NEEDS_GROUND = /^U[0-9]+ .*GND$/;
const attributeOf = (contact: string) => {
  if (GIVES.includes(contact)) return { providesPower: true };
  if (contact === 'J3 GND_2') return { providesGround: true };
  if (NEEDS_POWER.test(contact)) return { requiresPower: true };
  return NEEDS_GROUND.test(contact) ? { requiresGround: true } : {};
};
const attributesOf = ({ name, part }: Item) =>
  Object.fromEntries(part.pins.map((pin) => [pin, attributeOf(`${name} ${pin}`)]));
const connectionsOf = ({ part, nets }: Item, byNumber: boolean) =>
  Object.fromEntries(
    part.pins.flatMap((pin, i) => {
      const net = nets[pin];
      return typeof net === 'string'
        ? [[byNumber ? `pin${String(i + 1)}` : pin, `net.${net}`]]
        : [];
    }),
  );
/**
 * Contacts that share a supply go on one side, and the two of a signal on opposite sides. Otherwise KiCad misses some
 * labels: the wire goes round the part, or two labels land on the same spot.
 */
const sidesOf = ({ part: { pins }, nets }: Item) => {
  const sameAs = (pin: string) =>
    pins.filter((other) => nets[pin] !== null && nets[other] === nets[pin]);
  const isSignalPair = (pin: string) =>
    sameAs(pin).length === 2 && nets[pin]?.includes('_') === true;
  const supplies = pins
    .filter((pin) => sameAs(pin).length > 1 && !isSignalPair(pin))
    .toSorted((a, b) => String(nets[a]).localeCompare(String(nets[b])));
  const firsts = pins.filter((pin) => isSignalPair(pin) && sameAs(pin)[0] === pin);
  const seconds = pins.filter((pin) => isSignalPair(pin) && sameAs(pin)[1] === pin);
  const alone = pins.filter((pin) => sameAs(pin).length < 2);
  const half = Math.max(0, Math.ceil(pins.length / 2) - supplies.length - firsts.length);
  const downwards = 'top-to-bottom' as const;
  return {
    leftSide: { direction: downwards, pins: [...firsts, ...alone.slice(0, half), ...supplies] },
    rightSide: { direction: downwards, pins: [...seconds, ...alone.slice(half)] },
  };
};
type Drawn = Readonly<{ item: Item; schX: number; schY: number }>;
const Piece = ({ item, schX, schY }: Drawn) => {
  const { name, part, at, value, isLeftOut } = item;
  const [pcbX, pcbY, pcbRotation = 0] = at;
  const common = {
    name,
    manufacturerPartNumber: part.number,
    doNotPlace: isLeftOut ?? false,
    footprint: <Footprint pads={part.pads} room={part.room} />,
    ...{ pcbX, pcbY, pcbRotation, schX, schY },
    // A section of its own, or else some neighbours get a wire and lose their label.
    schSectionName: name,
  };
  if (value?.endsWith('ohm'))
    return <resistor {...common} resistance={value} connections={connectionsOf(item, true)} />;
  if (value?.endsWith('F'))
    return <capacitor {...common} capacitance={value} connections={connectionsOf(item, true)} />;
  return (
    <chip
      {...common}
      pinLabels={labelsOf(part.pins)}
      pinAttributes={attributesOf(item)}
      schPinArrangement={sidesOf(item)}
      noConnect={part.pins.filter((pin) => item.nets[pin] === null)}
      connections={connectionsOf(item, false)}
    />
  );
};

/** The drawing: two rows of three blocks. In each the chips first, and the small parts in rows of four below. */
const isSmall = ({ part }: Item) => part.pins.length === 2;
const heightOf = ({ part }: Item) => Math.ceil(part.pins.length / 2) * 0.2 + 1.2;
const Block = ({ items, x, y }: Readonly<{ items: readonly Item[]; x: number; y: number }>) => {
  const large = items.filter((item) => !isSmall(item));
  const small = items.filter(isSmall);
  const tops = large.map((_, i) =>
    large.slice(0, i).reduce((sum, item) => sum + heightOf(item), 0),
  );
  const end = large.reduce((sum, item) => sum + heightOf(item), 0);
  return (
    <>
      {large.map((item, i) => (
        <Piece
          key={item.name}
          item={item}
          schX={x + 9}
          schY={y - (tops[i] ?? 0) - heightOf(item) / 2}
        />
      ))}
      {small.map((item, i) => (
        <Piece
          key={item.name}
          item={item}
          schX={x + (i % 4) * 6}
          schY={y - end - 1 - Math.floor(i / 4) * 1.6}
        />
      ))}
    </>
  );
};

// A label at every contact, instead of drawn wires: with wires, the export lost the ground of two parts.
export default () => (
  <board {...SIZE} layers={LAYERS} routingDisabled schMaxTraceDistance={0}>
    {[-1, 1].flatMap((a) =>
      [-1, 1].map((b) => (
        <hole
          key={`${String(a)}${String(b)}`}
          diameter={HOLES.diameter}
          pcbX={a * HOLES.x}
          pcbY={b * HOLES.y}
        />
      )),
    )}
    {Object.entries(BLOCKS).map(([name, items], i) => (
      <Block key={name} items={items} x={(i % 3) * 26} y={-Math.floor(i / 3) * 28} />
    ))}
  </board>
);

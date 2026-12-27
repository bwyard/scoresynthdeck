import { type Part, TPS7A2033 } from './parts';

/** Four parts, only to see whether KiCad accepts what tscircuit writes. Not a piece of the real board. */
const Footprint = ({ pads }: Pick<Part, 'pads'>) => (
  <footprint>
    {pads.map(([pin, x, y, width, height]) => (
      <smtpad
        key={pin}
        portHints={[`pin${pin}`]}
        shape="rect"
        width={width}
        height={height}
        pcbX={x}
        pcbY={y}
      />
    ))}
  </footprint>
);
const labelsOf = (pins: readonly string[]) =>
  Object.fromEntries(pins.map((name, i) => [`pin${String(i + 1)}`, name]));

// A label at every contact, instead of drawn wires: with wires, the export lost the ground of two parts.
export default () => (
  <board width={20} height={15} layers={4} routingDisabled schMaxTraceDistance={0}>
    <chip
      name="U1"
      manufacturerPartNumber={TPS7A2033.number}
      pinLabels={labelsOf(TPS7A2033.pins)}
      pinAttributes={{
        OUT: { providesPower: true },
        IN: { requiresPower: true },
        GND: { requiresGround: true },
      }}
      noConnect={['NC']}
      footprint={<Footprint pads={TPS7A2033.pads} />}
      connections={{ IN: 'net.V5', EN: 'net.V5', GND: 'net.GND', OUT: 'net.V3' }}
    />
    <chip
      name="J1"
      pcbX={-8}
      pinLabels={{ pin1: 'V5', pin2: 'GND' }}
      pinAttributes={{ V5: { providesPower: true }, GND: { providesGround: true } }}
      footprint={
        <Footprint
          pads={[
            ['1', 0, 1, 1, 1],
            ['2', 0, -1, 1, 1],
          ]}
        />
      }
      connections={{ V5: 'net.V5', GND: 'net.GND' }}
    />
    <capacitor
      name="C1"
      capacitance="1uF"
      footprint="0603"
      pcbX={-4}
      connections={{ pin1: 'net.V5', pin2: 'net.GND' }}
    />
    <capacitor
      name="C2"
      capacitance="1uF"
      footprint="0603"
      pcbX={5}
      connections={{ pin1: 'net.V3', pin2: 'net.GND' }}
    />
  </board>
);

<script lang="ts">
  import { BUTTONS as CHOSEN } from '../../buttons.svelte';
  import { COMMANDS } from '../../commands';
  import { dialsOf } from '../../dials';
  import type { DeckSize } from '../../device/decks';
  import type { Area } from '../../device/measurements';
  import { isBlack } from '../../notes';
  import type { Session } from '../../session.svelte';
  import Knob from '../../sparks/Knob.svelte';
  import { ARROWS } from '../../steer';
  import DeckScreen from '../deck/DeckScreen.svelte';

  type Props = {
    session: Session;
    deck: DeckSize;
    /** Pixels per millimetre. */
    scale: number;
  };
  const { session, deck, scale }: Props = $props();

  /** The width a dial is drawn at before it is made smaller. */
  const DIAL_PIXELS = 56;
  /** How high the words on the buttons are, in millimetres. */
  const WORDS = 2.1;
  const PANEL_BUTTONS = [...CHOSEN, 'octaveDown', 'octaveUp'] as const;

  const pixels = (millimetres: number) => `${String(millimetres * scale)}px`;
  const { master, mixing } = $derived(session);
  /** They do the same on every page. */
  const faders = $derived([
    { dial: master.dial, turnTo: master.turnTo },
    ...mixing.dials.map((dial) => ({
      dial,
      turnTo: (value: number) => {
        mixing.turnTo(dial.knob, value);
      },
    })),
  ]);
  const sliders = $derived(
    deck.sliders.map((slider) => ({
      slider,
      slot: slider.window ?? slider,
      isUp: slider.height > slider.width,
      fader: faders.find(({ dial }) => dial.name === slider.name),
    })),
  );
  const dials = $derived(dialsOf(session.dials, deck.knobs.length));
  const keys = $derived(deck.keys.map((key, at) => ({ key, note: session.lowest + at })));
  const buttons = $derived(
    deck.buttons.map((box, at) => {
      const name = PANEL_BUTTONS[at] ?? 'play';
      const command = session.buttons.jobOf(name) ?? name;
      return { box, label: COMMANDS[command], press: session.commands[command] };
    }),
  );
  const place = ({ x, y, width, height }: Area) =>
    `left: ${pixels(x)}; top: ${pixels(y)}; width: ${pixels(width)}; height: ${pixels(height)}`;
  /** A slider that goes up is one that lies down, turned around its middle. */
  const lying = ({ x, y, width, height }: Area): Area => ({
    x: x + (width - height) / 2,
    y: y + (height - width) / 2,
    width: height,
    height: width,
  });
  const finger = (event: PointerEvent) => `p${String(event.pointerId)}`;
</script>

<div
  class="case"
  style:width={pixels(deck.width)}
  style:height={pixels(deck.height)}
  style:--corner={pixels(deck.corner)}
  style:--words={pixels(WORDS)}
>
  <div class="glass" style={place(deck.glass)}></div>
  <div
    class="picture"
    style="{place(deck.picture)}; --zoom: {(deck.picture.width * scale) / deck.drawn.width}"
  >
    <DeckScreen {session} height={deck.drawn.height} knobCount={deck.knobs.length} />
  </div>
  {#each buttons as { box, label, press } (box.name)}
    <button type="button" style={place(box)} onclick={() => press()}>{label}</button>
  {/each}
  {#each deck.arrows as arrow, at (arrow.name)}
    <button
      type="button"
      style={place(arrow)}
      onmousedown={(event) => {
        // The place on the screen stays chosen.
        event.preventDefault();
      }}
      onclick={() => {
        session.pressButton(ARROWS[at] ?? 'ok');
      }}>{arrow.name}</button
    >
  {/each}
  {#each deck.pads as pad, at (pad.name)}
    <button
      type="button"
      style={place(pad)}
      aria-label={pad.name}
      class={{ lit: session.lights.isPlaying(at + 1) }}
      onpointerdown={(event) => {
        session.hitPad(finger(event), at + 1);
      }}>{at + 1}</button
    >
  {/each}
  {#each deck.knobs as knob, at (knob.name)}
    <div class="knob" style={place(knob)}>
      <div style:zoom={(knob.width * scale) / DIAL_PIXELS}>
        <Knob
          label={knob.name}
          value={dials[at]?.value ?? 0}
          text={dials[at] && `${dials[at].name} ${dials[at].text}`}
          places={dials[at]?.choices.length}
          onchange={(value) => {
            session.turnTo(dials[at]?.knob ?? at, value);
          }}
        />
      </div>
    </div>
  {/each}
  {#each sliders as { slider, slot, isUp, fader } (slider.name)}
    <span class="name" style={place({ ...slider, y: slider.y - 3.2, height: 3 })}
      >{slider.name}</span
    >
    <input
      type="range"
      class={{ up: isUp }}
      style={place(
        isUp
          ? lying({ ...slot, x: slider.x, width: slider.width })
          : { ...slot, y: slider.y, height: slider.height },
      )}
      aria-label={slider.name}
      aria-valuetext={fader?.dial.text}
      min={0}
      max={100}
      value={(fader?.dial.value ?? 0) * 100}
      oninput={(event) => {
        fader?.turnTo(event.currentTarget.valueAsNumber / 100);
      }}
    />
  {/each}
  {#each keys as { key, note } (key.name)}
    <button
      type="button"
      style={place(key)}
      aria-label={key.name}
      class={[
        isBlack(note) ? 'black' : 'white',
        { lit: session.lights.isLit(session.keysPart, note) },
      ]}
      onpointerdown={(event) => {
        event.currentTarget.releasePointerCapture(event.pointerId);
        session.hitKey(finger(event), note);
      }}
      onpointerenter={(event) => {
        session.slide(finger(event), note);
      }}
    ></button>
  {/each}
</div>

<style>
  .case {
    position: relative;
    box-sizing: border-box;
    flex: none;
    margin: 0 auto;
    background: var(--case);
    border-radius: var(--corner);
    box-shadow: 0 0 0 1px #5a5465;
  }
  .case > * {
    position: absolute;
    box-sizing: border-box;
  }
  .glass {
    background: #050406;
    border-radius: 2px;
    box-shadow: 0 0 0 2px #232029;
  }
  .picture {
    overflow: hidden;
  }
  .case > button {
    padding: 0;
    font-size: max(var(--words), 7px);
    border-radius: 5px;
    touch-action: none;
  }
  .case > .white:not(.lit) {
    background: #f3efe6;
  }
  .case > .black:not(.lit) {
    background: #1a181e;
  }
  .name {
    overflow: visible;
    font-size: max(var(--words), 7px);
    line-height: 1;
    text-align: center;
    white-space: nowrap;
  }
  input {
    margin: 0;
    accent-color: var(--accent);
  }
  /* The browser of Linux does not draw a slider with vertical writing upright. */
  .up {
    transform: rotate(-90deg);
  }
  .knob :global(span) {
    display: none;
  }
</style>

<script lang="ts">
  import { BUTTONS as CHOSEN } from '../../buttons.svelte';
  import { COMMANDS } from '../../commands';
  import type { DeckSize } from '../../device/decks';
  import { type Area, PICTURE } from '../../device/measurements';
  import { isBlack } from '../../notes';
  import { PIANO } from '../../parts';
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
  const dials = $derived(deck.knobs.map((_, at) => session.dials.find(({ knob }) => knob === at)));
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
    style="{place(deck.picture)}; --zoom: {(deck.picture.width * scale) / PICTURE.width}"
  >
    <DeckScreen {session} />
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
      class={{ lit: session.lights.isLit(at + 1, session.parts[at + 1]?.note ?? 0) }}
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
            session.turnTo(at, value);
          }}
        />
      </div>
    </div>
  {/each}
  {#each keys as { key, note } (key.name)}
    <button
      type="button"
      style={place(key)}
      aria-label={key.name}
      class={[isBlack(note) ? 'black' : 'white', { lit: session.lights.isLit(PIANO, note) }]}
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
    background: linear-gradient(#37333f, #2b2832);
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
  .knob :global(span) {
    display: none;
  }
</style>

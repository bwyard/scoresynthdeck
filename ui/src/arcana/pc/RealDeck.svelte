<script lang="ts">
  import {
    ARROW_KEYS,
    BUTTONS,
    CASE,
    type Item,
    KEYS,
    KNOBS,
    PADS,
    PICTURE,
    PICTURE_BOX,
    SCREEN,
  } from '../../device/measurements';
  import { BUTTONS as CHOSEN } from '../../buttons.svelte';
  import { COMMANDS } from '../../commands';
  import Knob from '../../sparks/Knob.svelte';
  import { isBlack } from '../../notes';
  import DeckScreen from '../deck/DeckScreen.svelte';
  import { PIANO } from '../../parts';
  import type { Session } from '../../session.svelte';
  import { ARROWS } from '../../steer';

  type Props = { session: Session; onback: () => void };
  const { session, onback }: Props = $props();

  /** The width a dial is drawn at before it is made smaller. */
  const DIAL_PIXELS = 56;
  const PANEL_BUTTONS = [...CHOSEN, 'octaveDown', 'octaveUp'] as const;

  let width = $state(0);
  const perMillimetre = $derived(width / CASE.width);
  const dials = $derived(KNOBS.map((_, at) => session.dials.find(({ knob }) => knob === at)));

  const keys = $derived(KEYS.map((key, at) => ({ key, note: session.lowest + at })));

  const buttons = $derived(
    BUTTONS.map((box, at) => {
      const name = PANEL_BUTTONS[at] ?? 'play';
      const command = session.buttons.jobOf(name) ?? name;
      return { box, label: COMMANDS[command], press: session.commands[command] };
    }),
  );
  const place = (box: Pick<Item, 'x' | 'y' | 'width' | 'height'>) =>
    [
      ['left', box.x / CASE.width],
      ['top', box.y / CASE.height],
      ['width', box.width / CASE.width],
      ['height', box.height / CASE.height],
    ]
      .map(([side, part]) => `${String(side)}: ${String(Number(part) * 100)}%`)
      .join('; ');
  const finger = (event: PointerEvent) => `p${String(event.pointerId)}`;
</script>

<main>
  <h1 class="unseen">The real deck</h1>
  <div class="bar">
    <span>
      The real deck: {CASE.width / 10} by {CASE.height / 10} cm. Everything is in its true place and proportion.
    </span>
    <button type="button" onclick={onback}>Back</button>
  </div>

  <div
    class="case"
    style:--shape={CASE.width / CASE.height}
    style:--corner="{CASE.corner * perMillimetre}px"
    bind:clientWidth={width}
  >
    <div class="glass" style={place(SCREEN.window)}></div>
    <div
      class="picture"
      style="{place(PICTURE_BOX)}; --zoom: {(PICTURE_BOX.width * perMillimetre) / PICTURE.width}"
    >
      <DeckScreen {session} />
    </div>
    {#each buttons as { box, label, press } (box.name)}
      <button type="button" style={place(box)} onclick={() => press()}>{label}</button>
    {/each}
    {#each ARROW_KEYS as arrow, at (arrow.name)}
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
    {#each PADS as pad, at (pad.name)}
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
    {#each KNOBS as knob, at (knob.name)}
      <div class="knob" style={place(knob)}>
        <div style:zoom={(knob.width * perMillimetre) / DIAL_PIXELS}>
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
</main>

<style>
  .bar {
    display: flex;
    justify-content: center;
    align-items: center;
    gap: 1rem;
    height: 3rem;
    font-size: 0.8rem;
  }
  .case {
    position: relative;
    box-sizing: border-box;
    width: min(100vw - 2rem, (100vh - 4rem) * var(--shape));
    aspect-ratio: var(--shape);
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
    font-size: 0.62rem;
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

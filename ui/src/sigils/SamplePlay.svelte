<script lang="ts">
  import { inRange, noteName } from '../notes';
  import { PIANO } from '../parts';
  import { WAYS } from '../samples';
  import type { Session } from '../session.svelte';
  import Button from '../sparks/Button.svelte';
  import type { Cut } from '../types/Cut';

  type Props = { session: Session; cut: Cut; onname: () => void };
  /** How a sample plays. The simple things first, and the rest after More. */
  const { session, cut, onname }: Props = $props();
  const { sampling } = $derived(session);
  const isPad = $derived(session.selected !== PIANO);
  const part = $derived(session.parts[session.selected]);
  let isMore = $state(false);

  const FINEST = 0.05;
  const HUNDRED = 100;
  const PIANO_KEYS = { least: 0, most: 108 } as const;
  const signed = (value: number) => (value > 0 ? `+${String(value)}` : String(value));
  const pitch = $derived((part?.note ?? cut.root) - cut.root);
  /** A pad is tuned. For the keys it is said which of them plays the sample as it was recorded. */
  const tune = (by: number) => {
    if (isPad) session.tunePad(session.selected, by);
    else
      void sampling.changeCut(({ root }) => ({
        root: inRange(root + by, PIANO_KEYS.least, PIANO_KEYS.most),
      }));
  };
  const tunes = $derived([
    {
      name: isPad ? 'Pitch' : 'Its key',
      now: isPad ? signed(pitch) : noteName(cut.root),
      by: tune,
    },
    {
      name: 'Fine',
      now: signed(Math.round(cut.fine * HUNDRED)),
      by: (by: number) => {
        void sampling.changeCut(({ fine }) => ({ fine: inRange(fine + by * FINEST, -1, 1) }));
      },
    },
  ]);
</script>

<div>
  {#if isMore}
    <section aria-label="More for this sample">
      <Button size="tight" onclick={onname}>Give it a name</Button>
      <Button size="tight" disabled={cut.piece > 0} onclick={sampling.keepSettings}
        >Always begin like this</Button
      >
      <Button size="tight" onclick={sampling.takeOff}>Take off the list</Button>
      <Button
        size="tight"
        isOn
        aria-pressed="true"
        onclick={() => {
          isMore = false;
        }}>More</Button
      >
    </section>
  {:else}
    <section aria-label="How it plays">
      {#each WAYS as { play, name } (play)}
        <Button
          size="tight"
          isOn={cut.play === play}
          aria-pressed={cut.play === play}
          onclick={() => sampling.changeCut({ play })}>{name}</Button
        >
      {/each}
    </section>
  {/if}
  <section class="second" aria-label="Its key and more">
    {#each tunes as { name, now, by } (name)}
      <span role="group" aria-label={name}>
        <Button
          size="tight"
          aria-label={`${name}: lower`}
          onclick={() => {
            by(-1);
          }}>−</Button
        >
        <b><small>{name}</small>{now}</b>
        <Button
          size="tight"
          aria-label={`${name}: higher`}
          onclick={() => {
            by(1);
          }}>+</Button
        >
      </span>
    {/each}
    <Button
      size="tight"
      isOn={cut.backwards}
      aria-pressed={cut.backwards}
      onclick={() => sampling.changeCut(({ backwards }) => ({ backwards: !backwards }))}
      >Backwards</Button
    >
    <Button size="tight" disabled={!isPad} onclick={() => session.show('stops')}
      >Pads it stops</Button
    >
    {#if !isMore}
      <Button
        size="tight"
        aria-pressed="false"
        onclick={() => {
          isMore = true;
        }}>More</Button
      >
    {/if}
  </section>
</div>

<style>
  div {
    display: grid;
    gap: var(--gap);
  }
  section {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    grid-auto-rows: var(--touch);
    gap: var(--gap);
  }
  .second {
    grid-template-columns: 1.6fr 1.6fr 1.2fr 1.3fr 0.7fr;
  }
  span {
    display: grid;
    grid-template-columns: 1fr 1.4fr 1fr;
    align-items: stretch;
    text-align: center;
  }
  b {
    align-self: center;
    line-height: 1.3;
  }
  small {
    display: block;
    font-size: 0.9em;
    font-weight: normal;
    white-space: nowrap;
  }
</style>

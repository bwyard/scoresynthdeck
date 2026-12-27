<script lang="ts">
  import SettingsHead from './SettingsHead.svelte';
  import { noteName } from '../notes';
  import { colourOf, PIANO } from '../parts';
  import type { Session } from '../session.svelte';
  import Button from '../sparks/Button.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();

  const pads = $derived(session.beatParts.filter((part) => part !== PIANO));
  /** The piano is no pad, so then it begins with the first one. */
  const chosen = $derived(session.selected === PIANO ? 1 : session.selected);
</script>

<div class="page">
  <SettingsHead {session} page="pad" next="Pick a pad and change it" />
  <section>
    <div class="pads" role="group" aria-label="Which pad">
      {#each pads as pad (pad)}
        <Button
          size="tight"
          isOn={pad === chosen}
          aria-pressed={pad === chosen}
          onclick={() => {
            session.hearPart(pad);
          }}
        >
          <span><b style:border-color={colourOf(pad)}>{pad}</b> {session.padName(pad)}</span>
        </Button>
      {/each}
    </div>
    <div class="chosen" role="group" aria-label={`Pad ${String(chosen)}`}>
      <h2>Pad {chosen}: {session.padName(chosen)}</h2>
      <Button
        onclick={() => {
          session.hearPart(chosen);
          return session.show('sounds');
        }}>Pick another sound</Button
      >
      <Button
        onclick={() => {
          session.hearPart(chosen);
          return session.show('stops');
        }}>Pads it stops</Button
      >
      <p>Its note</p>
      <div class="note">
        <Button
          aria-label="Lower note"
          onclick={() => {
            session.tunePad(chosen, -1);
          }}>−</Button
        >
        <strong>{noteName(session.parts[chosen]?.note ?? 0)}</strong>
        <Button
          aria-label="Higher note"
          onclick={() => {
            session.tunePad(chosen, 1);
          }}>+</Button
        >
      </div>
      <p>Steps that are already in the beat keep their note.</p>
    </div>
  </section>
</div>

<style>
  .page {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    gap: 0.4rem;
    min-height: 0;
  }
  section {
    display: grid;
    /* So wide that a number and a long word fit on one line, also in the wider letters of Linux. */
    grid-template-columns: minmax(0, 2.4fr) minmax(0, 1fr);
    gap: 0.8rem;
    min-height: 0;
  }
  .pads {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    grid-auto-rows: 1fr;
    gap: 0.35rem;
  }
  .pads > :global(button) {
    padding: 0 0.1rem;
  }
  /* The colour of its row in the beat. */
  b {
    border-bottom: 3px solid;
  }
  span {
    display: block;
    line-height: 1.25;
  }
  .chosen {
    display: grid;
    align-content: space-evenly;
    gap: 0.3rem;
  }
  .note {
    display: grid;
    grid-template-columns: 1fr 1fr 1fr;
    align-items: center;
    text-align: center;
  }
  strong {
    font-size: 1.4rem;
  }
  p {
    margin: 0;
  }
</style>

<script lang="ts">
  import { onDestroy } from 'svelte';
  import { secondsOf } from '../length';
  import { goInto } from '../over';
  import type { Session } from '../session.svelte';
  import { barsText, LOOPS } from '../song';
  import Button from '../sparks/Button.svelte';

  type Props = { session: Session };
  /** Eight large boxes to choose how long the loop is. It is heard at once, so it stays open. */
  const { session }: Props = $props();
  const { looping, tape } = $derived(session);
  const { tempo } = $derived(tape.song);
  const { bars, most, boxes } = $derived(looping.chosen);
  // It also leaves when its layer is gone, and then it stays away.
  onDestroy(() => {
    looping.close();
  });
</script>

<section aria-label="Loop" {@attach goInto('[aria-pressed=true]')}>
  <header>
    <h2>Loop {barsText(boxes.count)}, {boxes.seconds} seconds</h2>
    <Button onclick={looping.close}>Close</Button>
  </header>
  <div>
    {#each LOOPS as length (length)}
      <button
        type="button"
        class={{ inside: length <= bars }}
        disabled={length > most}
        aria-pressed={length === bars}
        aria-label="{length}, {secondsOf(length, tempo)} seconds"
        onclick={() => looping.choose(length)}
      >
        <b>{length}</b>
        <small>{secondsOf(length, tempo)} s</small>
      </button>
    {/each}
  </div>
  {#if looping.text}<p role="alert">{looping.text}</p>{/if}
</section>

<style>
  section {
    display: grid;
    gap: 0.6em;
    padding: 0.8em 1em;
    background: #2b2833;
    border: 2px solid var(--accent);
    border-radius: 12px;
    box-shadow: 0 12px 40px #000c;
  }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  h2 {
    margin: 0;
    font-size: 1.25rem;
  }
  div {
    display: grid;
    grid-template-columns: repeat(8, minmax(0, 1fr));
    gap: 0.5em;
  }
  button {
    display: grid;
    place-content: center;
    height: 4.8em;
    padding: 0;
    background: none;
    border: 2px dashed #8a8495;
  }
  .inside {
    color: var(--on-accent);
    background: var(--accent);
    border-color: transparent;
  }
  b {
    font-size: 1.4rem;
    line-height: 1.2;
  }
  small {
    font-size: 0.8rem;
    white-space: nowrap;
  }
  p {
    margin: 0;
    font-weight: bold;
  }
</style>

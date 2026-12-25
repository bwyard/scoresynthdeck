<script lang="ts">
  import { noteName } from './deck';

  type Props = {
    title: string;
    steps: (number | null)[];
    /** The step that plays now. */
    now: number | null;
    named: boolean;
    ontoggle: (step: number) => void;
  };
  const { title, steps, now, named, ontoggle }: Props = $props();
</script>

<section>
  <span>Beat for {title}</span>
  {#each steps as note, at (at)}
    <button
      class={{ strong: at % 4 === 0, on: note !== null, now: now === at }}
      aria-label="Step {at + 1}"
      aria-pressed={note !== null}
      onclick={() => ontoggle(at)}>{note !== null && named ? noteName(note) : ''}</button
    >
  {/each}
</section>

<style>
  section {
    display: grid;
    grid-template-columns: 84px repeat(16, 1fr);
    gap: 0.35rem;
    align-items: center;
    font-size: 0.8rem;
  }
  button {
    height: 40px;
    padding: 0;
    font-size: 0.72rem;
  }
  .strong {
    background: #5d5669;
  }
  .on {
    background: var(--accent);
    color: #1c1206;
  }
  .now {
    box-shadow: inset 0 0 0 3px #fff;
  }
</style>

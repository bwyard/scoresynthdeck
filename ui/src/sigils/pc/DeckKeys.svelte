<script lang="ts">
  import type { Item } from '../../device/measurements';
  import { isBlack, noteName } from '../../notes';
  import type { Placer } from '../../placing';
  import { createRoving } from '../../roving.svelte';
  import type { Session } from '../../session.svelte';
  import Held from '../../sparks/Held.svelte';

  type Props = { session: Session; keys: readonly Item[]; place: Placer };
  const { session, keys, place }: Props = $props();
  const notes = $derived(keys.map((key, at) => ({ key, note: session.lowest + at })));
  let group = $state<HTMLElement>();
  const roving = createRoving(() => keys.length, 1);
  const moveFrom = (at: number) => (key: string) => {
    const next = roving.after(at, key);
    if (next !== undefined) group?.querySelectorAll('button')[next]?.focus();
    return next !== undefined;
  };
</script>

<div bind:this={group} role="group" aria-label="Piano keys">
  {#each notes as { key, note }, at (key.name)}
    <Held
      label="{key.name}, {noteName(note)}"
      tabindex={roving.tabindex(at)}
      onmove={moveFrom(at)}
      style={place(key)}
      class={[
        isBlack(note) ? 'black' : 'white',
        { lit: session.lights.isLit(session.keysPart, note) },
      ]}
      onpress={(by) => {
        roving.stay(at);
        session.hitKey(by, note);
      }}
      onslide={(by) => {
        session.slide(by, note);
      }}
    />
  {/each}
</div>

<style>
  div {
    display: contents;
  }
  div :global(button) {
    border: 1px solid #1a181e;
    border-radius: 7%;
  }
  /* Pressed down, so that it is not only another colour. */
  div :global(.lit) {
    box-shadow: inset 0 4px 6px #0008;
    transform: translateY(1px);
  }
  div :global(.white:not(.lit)) {
    background: var(--paint-white);
  }
  div :global(.black:not(.lit)) {
    background: var(--paint-black);
  }
</style>

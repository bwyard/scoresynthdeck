<script lang="ts">
  import Reading from '../glyphs/Reading.svelte';
  import { readLicences } from '../licences';
  import Button from '../sparks/Button.svelte';

  // Only read when somebody looks, because it is long.
  const all = import('../licences.txt?raw').then((it) => readLicences(it.default));
  const ORDERS = [
    { name: 'By name', order: 'byName' },
    { name: 'By licence', order: 'byLicence' },
  ] as const;
  let chosen = $state<(typeof ORDERS)[number]['order']>('byName');
</script>

<div>
  <section aria-label="Order of the list">
    {#each ORDERS as { name, order } (order)}
      <Button
        isOn={order === chosen}
        aria-pressed={order === chosen}
        onclick={() => {
          chosen = order;
        }}>{name}</Button
      >
    {/each}
  </section>
  {#await all then lists}
    {#key chosen}
      <Reading label="All licences" pages={lists[chosen]}>
        {#snippet text(at: number)}<pre>{lists[chosen][at]?.text}</pre>{/snippet}
      </Reading>
    {/key}
  {/await}
</div>

<style>
  div {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    gap: 0.4em;
    min-height: 0;
  }
  section {
    display: flex;
    gap: 0.3em;
  }
  pre {
    margin: 0;
    font: inherit;
    font-size: 0.85em;
    line-height: 1.35;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    user-select: text;
  }
</style>

<script lang="ts">
  import type { Snippet } from 'svelte';
  import { onPage, pagesOf, pageWith } from '../find';
  import { type Entry, isSame, type Place } from '../ready';

  import Button from '../sparks/Button.svelte';

  type Props = {
    entries: readonly Entry[];
    /** The sound that is chosen now. */
    place: Place | undefined;
    columns: number;
    rows: number;
    /** For a list with sounds from more than one group. */
    showsGroup?: boolean;
    /** Begins at the page with the chosen sound, and not at the first. */
    followsPlace?: boolean;
    /** What to say when there is nothing. */
    empty: string;
    onpick: (place: Place) => void;
    /** Two buttons for the last corner. */
    children: Snippet;
  };
  const {
    entries,
    place,
    columns,
    rows,
    showsGroup = false,
    followsPlace = false,
    empty,
    onpick,
    children,
  }: Props = $props();

  const size = $derived(columns * rows - 2);
  const pages = $derived(pagesOf(entries.length, size));
  const chosen = $derived(
    followsPlace ? entries.findIndex((entry) => isSame(entry.place, place)) : 0,
  );
  const first = $derived(pageWith(chosen, entries.length, size));
  let turned = $derived(first);
  const page = $derived(turned % pages);
</script>

<div class="sounds" style:--columns={columns} style:--rows={rows}>
  {#each onPage(entries, size, page) as { name, group, place: here } (`${here.list} ${name}`)}
    <Button
      size="tight"
      isOn={isSame(here, place)}
      aria-pressed={isSame(here, place)}
      aria-label={showsGroup ? `${name}, ${group}` : undefined}
      onclick={() => {
        onpick(here);
      }}
      >{name}{#if showsGroup}<small>{group}</small>{/if}</Button
    >
  {:else}
    <p>{empty}</p>
  {/each}
  <div class={{ tools: true, paged: pages > 1 }}>
    {#if pages > 1}
      <Button
        size="tight"
        onclick={() => {
          turned = page + 1;
        }}>More<small>page {page + 1} of {pages}</small></Button
      >
    {/if}
    {@render children()}
  </div>
</div>

<style>
  .sounds {
    display: grid;
    grid-template-columns: repeat(var(--columns), minmax(0, 1fr));
    grid-template-rows: repeat(var(--rows), minmax(0, 1fr));
    gap: 0.3rem;
    min-height: 0;
  }
  /* Always in the same corner, whatever is in the list. */
  .tools {
    grid-column: -3 / -1;
    grid-row: -2 / -1;
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 0.3rem;
  }
  .paged {
    grid-column: -4 / -1;
    grid-template-columns: repeat(3, minmax(0, 1fr));
  }
  p {
    grid-column: 1 / -1;
    grid-row: 1 / span 3;
    align-self: center;
    margin: 0;
    padding: 0 1.5rem;
    font-size: 1rem;
    text-align: center;
  }
  small {
    display: block;
    font-size: 0.7rem;
    line-height: 1.2;
    opacity: 0.8;
  }
</style>

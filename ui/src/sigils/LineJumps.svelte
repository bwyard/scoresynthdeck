<script lang="ts">
  import type { Listing } from '../listing.svelte';
  import Button from '../sparks/Button.svelte';

  type Props = { listing: Listing };
  const { listing }: Props = $props();
  const jumps = $derived([
    { name: 'Bar before', note: 'bar', sign: '▲', isBar: true, by: -1 },
    { name: 'Line before', note: 'line', sign: '▲', isBar: false, by: -1 },
    { name: 'Next line', note: 'line', sign: '▼', isBar: false, by: 1 },
    { name: 'Next bar', note: 'bar', sign: '▼', isBar: true, by: 1 },
  ]);
</script>

{#each jumps as { name, note, sign, isBar, by } (name)}
  <Button
    aria-label={name}
    {note}
    disabled={isBar && !listing.hasBars}
    onclick={() => {
      if (isBar) listing.goToBar(by);
      else listing.goTo(listing.at + by);
    }}>{sign}</Button
  >
{/each}

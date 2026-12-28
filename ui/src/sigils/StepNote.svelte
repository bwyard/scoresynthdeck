<script lang="ts">
  import type { Session } from '../session.svelte';
  import Button from '../sparks/Button.svelte';
  import NoteTurners from './NoteTurners.svelte';

  type Props = { session: Session };
  /** The note of one line. How loud and how long it is stands here only next to those columns. */
  const { session }: Props = $props();
  const { listing } = $derived(session);
  const { played } = $derived(listing.row);
  const isAll = $derived(session.calm.has('every line'));
</script>

<NoteTurners {listing} show={isAll ? ['step', 'note', 'loudness', 'length'] : ['note']} />
<div class={{ large: !isAll }}>
  {#if !played || listing.hasChords}
    <Button onclick={listing.add}>Add {listing.adds}</Button>
  {/if}
  {#if played}
    <Button onclick={listing.toggle}>Take away</Button>
  {/if}
</div>

<style>
  div {
    display: grid;
    grid-auto-columns: auto;
    grid-auto-flow: column;
    gap: 0.3em;
    white-space: nowrap;
  }
  .large {
    grid-auto-flow: row;
    gap: 0.6em;
  }
  .large > :global(button) {
    min-height: 3.6em;
  }
</style>

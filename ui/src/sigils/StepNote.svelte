<script lang="ts">
  import type { Session } from '../session.svelte';
  import Button from '../sparks/Button.svelte';
  import NoteTurners from './NoteTurners.svelte';

  type Props = { session: Session };
  /** The note of one line: what it is, how loud and how long. */
  const { session }: Props = $props();
  const { listing } = $derived(session);
  const { played } = $derived(listing.row);
  const isAll = $derived(session.calm.has('every line'));
</script>

<NoteTurners
  {listing}
  show={[...(isAll ? (['step'] as const) : []), 'note', 'loudness', 'length']}
/>
<div>
  {#if !played || listing.hasChords}
    <Button onclick={listing.add}>Add {listing.adds}</Button>
  {/if}
  {#if played}
    <Button onclick={listing.toggle}>Take out</Button>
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
</style>

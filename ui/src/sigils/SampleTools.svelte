<script lang="ts">
  import { cutOf } from '../samples';
  import type { Session } from '../session.svelte';
  import Button from '../sparks/Button.svelte';

  type Props = { session: Session };
  /** What can be done with own samples, above their list. */
  const { session }: Props = $props();
  const isSample = $derived(cutOf(session.parts[session.selected]) !== undefined);
</script>

<div role="group" aria-label="My samples">
  <Button size="tight" onclick={() => session.show('files')}>Open a sample</Button>
  <Button size="tight" onclick={() => session.show('record')}>Record a sample</Button>
  <Button size="tight" disabled={!isSample} onclick={() => session.show('sample')}
    >Change this sample</Button
  >
  <Button size="tight" onclick={() => session.show('kits')}>Drum kits</Button>
</div>

<style>
  div {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: 0.3em;
  }
</style>

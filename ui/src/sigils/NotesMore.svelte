<script lang="ts">
  import MoreBox from '../glyphs/MoreBox.svelte';
  import MoreRow from '../glyphs/MoreRow.svelte';
  import type { Session } from '../session.svelte';
  import Button from '../sparks/Button.svelte';
  import LineJumps from './LineJumps.svelte';
  import NoteTurners from './NoteTurners.svelte';
  import StepTools from './StepTools.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { calm, listing, more } = $derived(session);
  const isAll = $derived(calm.has('every line'));
  const newLayer = () => {
    more.close();
    void listing.newLayer();
  };
</script>

<MoreBox name="More" onclose={more.close}>
  {#if !listing.closed}
    <MoreRow name="List">
      <Button
        isOn={isAll}
        aria-pressed={isAll}
        onclick={() => {
          calm.toggle('every line');
        }}>Show everything</Button
      >
      {#if !isAll}<LineJumps {listing} />{/if}
    </MoreRow>
    {#if !isAll}
      <MoreRow name="This note">
        <NoteTurners {listing} show={['step', 'loudness', 'length']} />
      </MoreRow>
    {/if}
    <StepTools {session} />
  {/if}
  <MoreRow name="Layers">
    <Button onclick={newLayer}>New layer</Button>
    {#if !listing.closed}
      {const { hearing } = $derived(listing)}
      <Button isOn={hearing.isAlone} aria-pressed={hearing.isAlone} onclick={hearing.toggleAlone}
        >{listing.hasChords ? 'Only this layer' : 'Only this beat'}</Button
      >
    {/if}
    <Button onclick={session.commands.build}>All parts</Button>
  </MoreRow>
  {#if listing.about && !listing.closed}<p>{listing.about}</p>{/if}
</MoreBox>

<style>
  p {
    margin: 0;
  }
</style>

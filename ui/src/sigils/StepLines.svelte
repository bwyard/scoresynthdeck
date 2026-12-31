<script lang="ts">
  import ButtonRow from '../glyphs/ButtonRow.svelte';
  import Turner from '../glyphs/Turner.svelte';
  import { loudnessText } from '../listing-text';
  import { noteName } from '../notes';
  import type { Session } from '../session.svelte';
  import Button from '../sparks/Button.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { listing } = $derived(session);
  const { picking } = $derived(listing);
  const { edge } = $derived(picking);
  const canFill = $derived(session.shows('Fill with'));
</script>

<!-- What can be done with all lines that are picked. -->
<ButtonRow>
  <Button onclick={listing.copy}>Copy</Button>
  <Button onclick={listing.cut}>Cut</Button>
  <Button onclick={picking.all}>Pick all</Button>
</ButtonRow>
<Turner
  name="Lowest"
  text={edge && noteName(edge.note)}
  less="All lower"
  more="All higher"
  onturn={(by) => picking.nudge('note', by)}
/>
<Turner
  name="Loudest"
  text={edge?.loudness === undefined ? undefined : loudnessText(edge.loudness)}
  less="All softer"
  more="All louder"
  onturn={(by) => picking.nudge('loudness', by)}
/>
{#if canFill}
  <Turner
    name="Every"
    text={picking.every === 1 ? 'step' : `${String(picking.every)} steps`}
    less="Fill more often"
    more="Fill less often"
    onturn={picking.fillFurther}
  />
{/if}
<ButtonRow>
  {#if canFill}<Button onclick={picking.fill}>Fill with {listing.adds}</Button>{/if}
  <Button onclick={listing.togglePanel}>Close</Button>
</ButtonRow>

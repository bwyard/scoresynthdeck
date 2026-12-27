<script lang="ts">
  import ButtonRow from '../glyphs/ButtonRow.svelte';
  import Turner from '../glyphs/Turner.svelte';
  import { lengthText, loudnessText } from '../listing';
  import { noteName } from '../notes';
  import type { Session } from '../session.svelte';
  import Button from '../sparks/Button.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { listing } = $derived(session);
  const { played } = $derived(listing.row);
  const text = <Value,>(value: Value | undefined, inWords: (value: Value) => string) =>
    value === undefined ? undefined : inWords(value);
  const turners = $derived([
    {
      what: 'note',
      name: 'Note',
      text: text(played?.note, noteName),
      less: 'Lower note',
      more: 'Higher note',
    },
    {
      what: 'loudness',
      name: 'Loudness',
      text: text(played?.loudness, loudnessText),
      less: 'Softer',
      more: 'Louder',
    },
    {
      what: 'length',
      name: 'Length',
      text: text(played?.length, lengthText),
      less: 'Shorter',
      more: 'Longer',
    },
  ] as const);
  const { rightStep } = $derived(listing);
</script>

<!-- Everything about the note of one line. -->
<Turner
  name="Step"
  text={played && String(listing.stepInBar)}
  less="Earlier"
  more="Later"
  onturn={listing.move}
  fix={rightStep === undefined
    ? undefined
    : { name: `Put on step ${String(rightStep + 1)}`, onclick: listing.straighten }}
/>
{#each turners as { what, ...turner } (what)}
  <Turner {...turner} onturn={(by) => listing.nudge(what, by)} />
{/each}
<ButtonRow>
  {#if !played || listing.hasChords}
    <Button onclick={listing.add}>Add {listing.adds}</Button>
  {/if}
  {#if played}
    <Button onclick={listing.toggle}>Take away</Button>
    <Button onclick={listing.showExtras}>Extras</Button>
  {/if}
</ButtonRow>

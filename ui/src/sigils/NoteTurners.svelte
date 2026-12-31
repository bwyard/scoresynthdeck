<script lang="ts">
  import Turner from '../glyphs/Turner.svelte';
  import { lengthText, loudnessText } from '../listing-text';
  import type { Listing } from '../listing.svelte';
  import { noteName } from '../notes';

  type What = 'step' | 'note' | 'loudness' | 'length';
  type Props = { listing: Listing; show: readonly What[] };
  /** What can be changed about the note of one line. */
  const { listing, show }: Props = $props();
  const { played } = $derived(listing.row);
  const { rightStep } = $derived(listing);
  const text = <Value,>(value: Value | undefined, inWords: (value: Value) => string) =>
    value === undefined ? undefined : inWords(value);
  const turners = $derived(
    (
      [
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
      ] as const
    ).filter(({ what }) => show.includes(what)),
  );
</script>

{#if show.includes('step')}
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
{/if}
{#each turners as { what, ...turner } (what)}
  <Turner {...turner} onturn={(by) => listing.nudge(what, by)} />
{/each}

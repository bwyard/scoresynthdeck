<script lang="ts">
  import Turner from '../glyphs/Turner.svelte';
  import type { Session } from '../session.svelte';
  import Button from '../sparks/Button.svelte';
  import ChoiceBox from '../sparks/ChoiceBox.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { listing } = $derived(session);
  const { extras } = $derived(listing);
</script>

<!-- What a note can have beyond the note itself. Most have none of it. -->
<Turner
  name="Chance"
  text={extras.chance}
  less="Plays less often"
  more="Plays more often"
  onturn={extras.chanceBy}
/>
<p>How often this note plays. It is the same each time the song begins.</p>
{#if extras.sounds}
  <label>
    <span>Sound</span>
    <ChoiceBox label="Sound of this note" {...extras.sounds} onchange={extras.pickSound} />
  </label>
{/if}
<p>
  {#if listing.hasChords}
    Only this note gets that sound. The rest of the layer stays as it is.
  {:else}
    In a beat, all notes have the sound of their pad.
  {/if}
</p>
<Button onclick={listing.togglePanel}>Close</Button>

<style>
  label {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    align-items: center;
    gap: 0.6em;
  }
  p {
    margin: 0;
    font-size: 0.8em;
    line-height: 1.3;
    opacity: 0.85;
  }
</style>

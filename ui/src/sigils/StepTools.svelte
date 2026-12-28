<script lang="ts">
  import ButtonRow from '../glyphs/ButtonRow.svelte';
  import Turner from '../glyphs/Turner.svelte';
  import type { Session } from '../session.svelte';
  import Button from '../sparks/Button.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { listing, tape } = $derived(session);
  const { writing, picking, hearing } = $derived(listing);
  const isArranged = $derived(tape.song.order.length > 0);
</script>

<!-- What is needed less often than one note: many lines, playing, and writing with the keys. -->
<ButtonRow>
  <Button onclick={picking.open}>Pick lines</Button>
  <Button onclick={picking.paste}>Paste</Button>
  {#if listing.row.played}
    <Button onclick={listing.showExtras}>Extras</Button>
  {/if}
</ButtonRow>
<ButtonRow>
  <Button onclick={listing.playFrom}>Play from here</Button>
  {#if isArranged}
    <Button isOn={!tape.isWhole} aria-pressed={!tape.isWhole} onclick={hearing.toggleWhole}
      >This part</Button
    >
  {/if}
</ButtonRow>
<ButtonRow>
  <Button isOn={hearing.isAlone} aria-pressed={hearing.isAlone} onclick={hearing.toggleAlone}
    >{listing.hasChords ? 'Only this layer' : 'Only this beat'}</Button
  >
  <Button isOn={writing.isOn} aria-pressed={writing.isOn} onclick={writing.toggle}
    >Keys write</Button
  >
</ButtonRow>
<Turner
  name="Go on by"
  text={String(writing.by)}
  less="Go on by less"
  more="Go on by more"
  onturn={writing.goOnFurther}
/>
<Turner
  name=""
  label="How long a step is"
  text={listing.gridText}
  less="Longer steps"
  more="Shorter steps"
  onturn={listing.gridBy}
/>

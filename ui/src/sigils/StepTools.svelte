<script lang="ts">
  import { isArranged } from '../arranging';
  import MoreRow from '../glyphs/MoreRow.svelte';
  import Turner from '../glyphs/Turner.svelte';
  import type { Session } from '../session.svelte';
  import Button from '../sparks/Button.svelte';

  type Props = { session: Session };
  /** Many lines, playing, and writing with the keys. */
  const { session }: Props = $props();
  const { listing, tape } = $derived(session);
  const { writing, picking, hearing } = $derived(listing);
  const hasKeysWrite = $derived(session.shows('Keys write'));
  const hasGoOn = $derived(session.shows('Go on by'));
  const hasOrder = $derived(isArranged(tape.song));
</script>

<MoreRow name="Lines">
  <Button onclick={picking.open}>Pick lines</Button>
  <Button onclick={picking.paste}>Paste</Button>
  <Button onclick={listing.playFrom}>Play from here</Button>
  {#if hasOrder}
    <Button isOn={!tape.isWhole} aria-pressed={!tape.isWhole} onclick={hearing.toggleWhole}
      >This part</Button
    >
  {/if}
  {#if listing.row.played}<Button onclick={listing.showExtras}>Extras</Button>{/if}
</MoreRow>
{#if hasKeysWrite || hasGoOn}
  <MoreRow name="Keys">
    {#if hasKeysWrite}
      <Button isOn={writing.isOn} aria-pressed={writing.isOn} onclick={writing.toggle}
        >Keys write</Button
      >
    {/if}
    {#if hasGoOn}
      <Turner
        name="Go on by"
        text={String(writing.by)}
        less="Go on by less"
        more="Go on by more"
        onturn={writing.goOnFurther}
      />
    {/if}
  </MoreRow>
{/if}
<MoreRow name="A step is">
  <Turner
    name=""
    label="How long a step is"
    text={listing.gridText}
    less="Longer steps"
    more="Shorter steps"
    onturn={listing.gridBy}
  />
</MoreRow>

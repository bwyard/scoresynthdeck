<script lang="ts">
  import Letters from '../glyphs/Letters.svelte';
  import SoundList from '../glyphs/SoundList.svelte';
  import type { Session } from '../session.svelte';

  import Button from '../sparks/Button.svelte';
  import TextBox from '../sparks/TextBox.svelte';

  type Props = { session: Session; onback: () => void };
  const { session, onback }: Props = $props();
  const { browsing } = $derived(session);
</script>

<div class="page">
  <div class="asked" role="group" aria-label="Type to find">
    <div class="line">
      <Button size="tight" onclick={onback}>◀ Groups</Button>
      <TextBox
        label="Name or group"
        placeholder="Name or group"
        value={browsing.text}
        onchange={browsing.find}
        {@attach (box: HTMLInputElement) => {
          box.focus();
        }}
      />
    </div>
    <Letters text={browsing.text} onchange={browsing.find} />
    <small>Looks through every sound, also the ones that are switched off.</small>
  </div>
  <!-- Other letters begin at the top again. -->
  {#key browsing.text}
    <SoundList
      shelf={session.shelf}
      entries={browsing.entries}
      place={session.place}
      columns={1}
      showsGroup
      empty="No sound has these letters. Press Delete to take one away."
      onpick={session.choose}
    />
  {/key}
</div>

<style>
  .page {
    display: grid;
    grid-template-columns: 11fr 8fr;
    gap: 0.7rem;
    min-height: 0;
  }
  .asked {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr) auto;
    gap: 0.3rem;
    min-height: 0;
  }
  .line {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    gap: 0.3rem;
  }
  small {
    font-size: 0.8rem;
    opacity: 0.85;
  }
</style>

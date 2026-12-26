<script lang="ts">
  import { find } from '../find';
  import Letters from '../glyphs/Letters.svelte';
  import MarkFavourite from '../glyphs/MarkFavourite.svelte';
  import SoundList from '../glyphs/SoundList.svelte';
  import Where from '../glyphs/Where.svelte';
  import { findPath } from '../paths';
  import { allEntries } from '../ready';
  import type { Session } from '../session.svelte';

  import Button from '../sparks/Button.svelte';
  import TextBox from '../sparks/TextBox.svelte';

  type Props = { session: Session; onback: () => void };
  const { session, onback }: Props = $props();

  let text = $state('');
  const found = $derived(find(allEntries(session.shelf), text));
  const change = (next: string) => {
    text = next;
  };
</script>

<Where message={session.message} path={findPath(session)} next="Tap letters, then pick a sound" />
<Letters {text} onchange={change} />
<div>
  <TextBox
    label="Name or group"
    placeholder="Name or group, such as bell or bass"
    value={text}
    onchange={change}
    {@attach (box: HTMLInputElement) => {
      box.focus();
    }}
  />
  <!-- Other letters begin at the first page again. -->
  {#key text}
    <SoundList
      entries={found}
      place={session.place}
      columns={3}
      rows={5}
      showsGroup
      empty="No sound has these letters. Press Delete to take one away."
      onpick={session.choose}
    >
      <MarkFavourite {...session.favourite} onclick={session.toggleFavourite} />
      <Button size="tight" onclick={onback}>Back to groups</Button>
    </SoundList>
  {/key}
</div>

<style>
  div {
    display: grid;
    grid-template-rows: 44px minmax(0, 1fr);
    gap: 0.3rem;
    min-height: 0;
  }
</style>

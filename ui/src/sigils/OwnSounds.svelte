<script lang="ts">
  import BlockName from '../glyphs/BlockName.svelte';
  import SoundButton from '../glyphs/SoundButton.svelte';
  import SwitchedOff from '../glyphs/SwitchedOff.svelte';
  import { familiesOf, isOff, isSame } from '../ready';
  import type { Session } from '../session.svelte';
  import Scroll from '../sparks/Scroll.svelte';

  type Props = { session: Session };
  /** The synths themselves, one switch after another. */
  const { session }: Props = $props();
  const { browsing, shelf } = $derived(session);
  const kinds = $derived(familiesOf(browsing.entries));
</script>

<Scroll columns={3} name="Sounds">
  {#each kinds as { name, entries } (name)}
    <BlockName {name} />
    {#each entries as entry, at (entry.place.at)}
      <SoundButton
        {entry}
        block={at === 0 ? name : undefined}
        isChosen={isSame(entry.place, session.place)}
        notes={[isOff(shelf, entry) && 'switched off']}
        onclick={() => {
          session.choose(entry.place);
        }}
      />
    {/each}
  {/each}
  {#if browsing.hidden > 0}
    <SwitchedOff
      text="{browsing.hidden} synths are switched off"
      onclick={() => session.show('shows')}
    />
  {/if}
</Scroll>

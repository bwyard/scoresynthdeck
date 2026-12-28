<script lang="ts">
  import BlockName from '../glyphs/BlockName.svelte';
  import SoundButton from '../glyphs/SoundButton.svelte';
  import SwitchedOff from '../glyphs/SwitchedOff.svelte';
  import { type Entry, isOff, isSame } from '../ready';
  import type { Session } from '../session.svelte';
  import Button from '../sparks/Button.svelte';
  import Scroll from '../sparks/Scroll.svelte';

  type Props = { session: Session };
  /** A group of ready-made sounds: a few that are far apart, and then one button for each family with the rest. */
  const { session }: Props = $props();
  const { browsing, shelf } = $derived(session);
  const open = $derived(browsing.families.find(({ name }) => name === browsing.family));

  const more = $derived(`More ${browsing.open.toLowerCase()}`);

  const synthOf = ({ name, synth }: Entry) => synth !== name && synth;
  const hasStar = ({ place }: Entry) =>
    shelf.favourites?.some((favourite) => isSame(favourite, place)) ?? false;
  const showSwitches = () => session.show('shows');
</script>

{#snippet sounds(block: string, entries: readonly Entry[])}
  {#each entries as entry, at (entry.place.at)}
    <SoundButton
      {entry}
      block={at === 0 ? block : undefined}
      isChosen={isSame(entry.place, session.place)}
      hasStar={hasStar(entry)}
      notes={[synthOf(entry), isOff(shelf, entry) && 'switched off']}
      onclick={() => {
        session.choose(entry.place);
      }}
    />
  {/each}
{/snippet}

{#if browsing.entries.length > 0}
  <Scroll columns={3} name="Sounds">
    {@render sounds(browsing.open, browsing.starters)}
    {#if browsing.families.length > 0}
      <BlockName name={more} />
      {#each browsing.families as { name, entries }, at (name)}
        {const isOpen = $derived(name === open?.name)}
        <Button
          size="tight"
          isLeft
          hasMark={isOpen}
          aria-expanded={isOpen}
          aria-label="{name}, {entries.length} more"
          data-block={at === 0 ? more : undefined}
          onclick={() => {
            browsing.openFamily(name);
          }}
          ><span class="line"><span>{isOpen ? '▾' : '▸'} {name}</span><i>{entries.length}</i></span
          ></Button
        >
      {/each}
      {#if open}
        {#key open.name}<BlockName name={open.name} isOpened />{/key}
        {@render sounds(open.name, open.entries)}
      {/if}
    {/if}
    {#if browsing.hidden > 0}
      <SwitchedOff
        text="{browsing.hidden} more {browsing.hidden === 1 ? 'is' : 'are'} switched off"
        onclick={showSwitches}
      />
    {/if}
  </Scroll>
{:else}
  <div class="nothing">
    <SwitchedOff
      text="All {browsing.hidden} sounds of this group are switched off. Songs and pads still play them."
      onclick={showSwitches}
    />
  </div>
{/if}

<style>
  .line {
    display: flex;
    justify-content: space-between;
    gap: 0.5rem;
  }
  i {
    font-style: normal;
    opacity: 0.7;
  }
  .nothing {
    align-self: center;
    padding: 0 1.5rem;
  }
</style>

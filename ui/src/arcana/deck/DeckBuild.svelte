<script lang="ts">
  import { isArranged, LONGEST_NAME, titleOf } from '../../arranging';
  import NameBox from '../../glyphs/NameBox.svelte';
  import TitleButton from '../../glyphs/TitleButton.svelte';
  import type { Session } from '../../session.svelte';
  import BuildBar from '../../sigils/BuildBar.svelte';
  import PartList from '../../sigils/PartList.svelte';
  import TopLine from '../../sigils/TopLine.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { tape, arranging, more } = $derived(session);
  const isTyping = $derived(more.box === 'ownName');
  const hasOrder = $derived(isArranged(tape.song));
</script>

<div class={{ typing: isTyping }}>
  <TopLine
    {session}
    about={tape.plays === 'change' ? 'Plays only the change' : undefined}
    hint={hasOrder ? session.calm.hint('build', 'Touch a part to open it') : undefined}
  >
    <TitleButton
      name={titleOf(tape.song, tape.song.open)}
      opens="Name of this part"
      hasList
      onclick={() => {
        more.open('name');
      }}
    />
  </TopLine>
  <PartList {session} />
  {#if isTyping}
    <!-- Without the key, letters for one part would go to the next one that is touched. -->
    {#key tape.song.open}
      <NameBox
        label="Own name"
        name={arranging.ownName ?? ''}
        longest={LONGEST_NAME}
        done="Take this name"
        ondone={(name) => {
          void arranging.setOwnName(name);
          more.close();
        }}
        onback={() => {
          more.open('name');
        }}
      />
    {/key}
  {:else}
    {#if !hasOrder}
      <p>
        This loop is your first part. Copy it, change the copy, and you have a verse and a chorus.
        Add gives you an empty part.
      </p>
    {/if}
    <BuildBar {session} />
  {/if}
</div>

<style>
  div {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr) auto auto;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--gap);
    min-height: 0;
  }
  div > :global([data-scrolls]) {
    grid-auto-rows: minmax(3.4em, 1fr);
    align-content: stretch;
    max-height: 100%;
    gap: 0.5em;
  }
  div > :global([data-scrolls] small) {
    font-size: 0.85rem;
  }
  .typing {
    grid-template-rows: auto minmax(3.4em, 1fr) auto;
  }
  p {
    margin: 0;
  }
</style>

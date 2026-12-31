<script lang="ts">
  import { whereText } from '../../arranging';
  import Where from '../../glyphs/Where.svelte';
  import type { Session } from '../../session.svelte';
  import BackToGrid from '../../sigils/BackToGrid.svelte';
  import LayerChange from '../../sigils/LayerChange.svelte';
  import LayerList from '../../sigils/LayerList.svelte';
  import Button from '../../sparks/Button.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
</script>

<div>
  <Where
    news={session.news}
    path={['Build', whereText(session.tape.song), 'Layers']}
    next="100 is as loud as it was made"
  >
    {#snippet before()}<BackToGrid {session} />{/snippet}
    <Button onclick={() => session.show('loops')}>Kept loops</Button>
    <Button onclick={session.grid.openNotes}>Notes</Button>
    <Button onclick={session.commands.build}>All parts</Button>
  </Where>
  <section>
    <LayerList layering={session.layering} />
    <LayerChange {session} />
  </section>
</div>

<style>
  div {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    grid-template-columns: minmax(0, 1fr);
    gap: 0.4em;
    min-height: 0;
  }
  section {
    display: grid;
    grid-template-columns: minmax(0, 1.5fr) minmax(0, 1fr);
    gap: 0.8em;
    min-height: 0;
  }
</style>

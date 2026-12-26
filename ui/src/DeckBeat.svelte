<script lang="ts">
  import { partName } from './parts';
  import type { Session } from './session.svelte';
  import SongSettings from './SongSettings.svelte';
  import Steps from './Steps.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
</script>

<div>
  <h2>
    {session.nameOf(session.part) ?? ''} on {partName(session.selected)}. Hit another pad to change
    it.
  </h2>
  <Steps {session} />
  <section><SongSettings tape={session.tape} /></section>
</div>

<style>
  div {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr) auto;
    gap: 0.6rem;
  }
  section {
    display: flex;
    gap: 2rem;
  }
</style>

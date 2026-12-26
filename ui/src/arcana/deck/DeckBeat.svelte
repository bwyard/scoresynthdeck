<script lang="ts">
  import { soundPath } from '../../paths';
  import type { Session } from '../../session.svelte';
  import SongSettings from '../../sigils/SongSettings.svelte';
  import Steps from '../../sigils/Steps.svelte';
  import Where from '../../glyphs/Where.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
</script>

<div>
  <Where
    message={session.message}
    path={[...soundPath(session), 'Beat']}
    next="Tap steps, or hit another pad"
  />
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

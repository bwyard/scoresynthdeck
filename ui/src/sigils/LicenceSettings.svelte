<script lang="ts">
  import type { Session } from '../session.svelte';
  import Licences from './Licences.svelte';
  import SettingsHead from './SettingsHead.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
</script>

<div>
  <SettingsHead {session} page="licences" next="Whose work is in here" />
  <Licences />
</div>

<style>
  div {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    gap: 0.4em;
    min-height: 0;
  }
</style>

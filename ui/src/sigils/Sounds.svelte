<script lang="ts">
  import type { Session } from '../session.svelte';
  import FindSound from './FindSound.svelte';
  import SoundGroups from './SoundGroups.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();

  let page = $state<'groups' | 'find' | 'back'>('groups');
</script>

<div class="picker">
  {#if page === 'find'}
    <FindSound
      {session}
      onback={() => {
        page = 'back';
      }}
    />
  {:else}
    <SoundGroups
      {session}
      isBack={page === 'back'}
      onfind={() => {
        page = 'find';
      }}
    />
  {/if}
</div>

<style>
  .picker {
    display: grid;
    grid-template-columns: 5fr 9fr;
    grid-template-rows: auto minmax(0, 1fr);
    gap: 0.35rem 0.7rem;
    min-height: 0;
  }
</style>

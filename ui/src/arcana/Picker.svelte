<script lang="ts">
  import Screen from '../sigils/Screen.svelte';
  import type { Session, Side } from '../session.svelte';
  import Songs from '../sigils/Songs.svelte';
  import Sounds from '../sigils/Sounds.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();

  const LISTS: Partial<Record<Side, typeof Songs>> = { sounds: Sounds, songs: Songs };
  const List = $derived(LISTS[session.side]);
</script>

<!-- Lists open on the screen. The real deck cannot hide its pads or buttons. -->
{#if List}
  <div>
    <List {session} />
  </div>
{:else}
  <Screen {session} />
{/if}

<style>
  div {
    display: grid;
    min-height: 0;
    background: #1d1b22;
    border: 3px solid #100e13;
    border-radius: 12px;
    padding: 0.5rem 0.7rem;
  }
</style>

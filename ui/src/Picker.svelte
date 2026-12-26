<script lang="ts">
  import Screen from './Screen.svelte';
  import type { Session, Side } from './session.svelte';
  import Songs from './Songs.svelte';
  import Sounds from './Sounds.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();

  const LISTS: Partial<Record<Side, typeof Songs>> = { sounds: Sounds, songs: Songs };
  const List = $derived(LISTS[session.side]);
</script>

<!-- Lists open on the screen. The real deck cannot hide its pads or buttons. -->
{#if List}
  <div>
    <List {session} />
    <p role="status">{session.message}</p>
  </div>
{:else}
  <Screen {session} />
{/if}

<style>
  div {
    position: relative;
    display: grid;
    min-height: 0;
    background: #1d1b22;
    border: 3px solid #100e13;
    border-radius: 12px;
    padding: 0.5rem 0.7rem;
  }
  p {
    position: absolute;
    top: 0.5rem;
    right: 0.7rem;
    max-width: 55%;
    margin: 0;
    overflow: hidden;
    font-size: 0.78rem;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>

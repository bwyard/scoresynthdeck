<script lang="ts">
  import PageList from '../../glyphs/PageList.svelte';
  import Where from '../../glyphs/Where.svelte';
  import type { Session } from '../../session.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const pages = [
    { name: 'Songs', note: 'Open, save or begin one', open: () => session.show('songs') },
    {
      name: 'Settings',
      note: 'Speaker, pads, buttons and more',
      open: () => session.show('settings'),
    },
    { name: 'Help', note: 'How to do everything', open: () => session.show('help') },
  ];
</script>

<div>
  <Where news={session.news} path={['Menu']} next="What do you want to open?" />
  <PageList label="All of the menu" {pages} />
</div>

<style>
  div {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    gap: 0.5rem;
    min-height: 0;
  }
</style>

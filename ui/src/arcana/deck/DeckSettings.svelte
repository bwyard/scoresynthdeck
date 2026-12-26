<script lang="ts">
  import Where from '../../glyphs/Where.svelte';
  import type { Session } from '../../session.svelte';
  import Button from '../../sparks/Button.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { gear, looks } = $derived(session);

  const isAutomatic = $derived(gear.speaker === null && gear.microphone === null);

  const pages = $derived([
    {
      side: 'gear',
      name: 'Speaker and microphone',
      now: isAutomatic ? 'Both automatic' : `${gear.speakerName}, ${gear.microphoneName}`,
    },
    { side: 'looks', name: 'Screen and colours', now: `${looks.colour} on ${looks.ground}` },
    { side: 'pad', name: 'Pads', now: 'What each of the 16 plays' },
    { side: 'buttons', name: 'Buttons', now: 'What each of them does' },
    { side: 'easy', name: 'Easier playing', now: session.easy.text || 'Off' },
  ] as const);
</script>

<div>
  <Where message={session.message} path={['Settings']} next="What do you want to change?" />
  <section aria-label="All settings">
    {#each pages as { side, name, now } (side)}
      <Button isLeft note={now} onclick={() => session.show(side)}>{name}</Button>
    {/each}
  </section>
</div>

<style>
  div {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    gap: 0.5rem;
    min-height: 0;
  }
  section {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    grid-auto-rows: 1fr;
    gap: 0.5rem;
  }
  section > :global(button) {
    padding-inline: 0.9rem;
    font-size: 1.15rem;
  }
  section :global(small) {
    overflow: hidden;
    font-size: 1rem;
    line-height: 1.4;
    text-overflow: ellipsis;
  }
</style>

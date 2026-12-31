<script lang="ts">
  import type { Session } from '../../session.svelte';
  import Songs from '../../sigils/Songs.svelte';

  import Button from '../../sparks/Button.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
</script>

<div>
  <Songs {session} />
  <section aria-label="This song">
    <Button onclick={session.tape.begin}>New song</Button>
    <Button onclick={session.commands.save}>Save this song</Button>
    <Button onclick={session.tape.exportSound}>Export a sound file</Button>
    <Button onclick={() => session.show('apart')}>Export its layers apart</Button>
  </section>
</div>

<style>
  div {
    display: grid;
    grid-template-columns: minmax(0, 1.6fr) minmax(0, 1fr);
    gap: 0.7rem;
    min-height: 0;
  }
  section {
    display: grid;
    align-content: start;
    gap: 0.5rem;
  }
</style>

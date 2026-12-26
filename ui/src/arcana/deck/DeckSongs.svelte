<script lang="ts">
  import type { Session } from '../../session.svelte';
  import Songs from '../../sigils/Songs.svelte';

  import Button from '../../sparks/Button.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
</script>

<div>
  <Songs {session} />
  <section>
    <Button onclick={session.tape.clear}>New song</Button>
    <Button onclick={session.commands.save}>Save this song</Button>
  </section>
</div>

<style>
  div {
    display: grid;
    grid-template-columns: minmax(0, 1.6fr) minmax(0, 1fr);
    gap: 1rem;
    min-height: 0;
  }
  section {
    display: grid;
    align-content: start;
    gap: 0.5rem;
  }
  section > :global(button) {
    min-height: 44px;
  }
</style>

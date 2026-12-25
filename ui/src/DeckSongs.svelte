<script lang="ts">
  import type { Session } from './session.svelte';
  import Songs from './Songs.svelte';

  type Props = { session: Session };
  const { session }: Props = $props();
</script>

<div>
  <Songs {session} />
  <section>
    <button onclick={session.tape.clear}>New song</button>
    <button onclick={session.commands.save}>Save this song</button>
    <p role="status">{session.message}</p>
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
  button {
    min-height: 44px;
  }
</style>

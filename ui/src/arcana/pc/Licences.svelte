<script lang="ts">
  import Button from '../../sparks/Button.svelte';

  type Props = { onback: () => void };
  const { onback }: Props = $props();
  // Only read when somebody looks, because it is long.
  const text = import('../../licences.txt?raw').then((it) => it.default);
</script>

<main>
  <header>
    <h1>Licences</h1>
    <Button size="small" onclick={onback}>Back</Button>
  </header>
  {#await text then shown}
    <pre>{shown}</pre>
  {/await}
</main>

<style>
  main {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    gap: 0.6rem;
    box-sizing: border-box;
    height: 100vh;
    padding: 1rem;
  }
  header {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  h1 {
    margin: 0;
    font-size: 1.1rem;
  }
  pre {
    margin: 0;
    overflow: auto;
    font-size: 0.75rem;
    white-space: pre-wrap;
    user-select: text;
  }
</style>

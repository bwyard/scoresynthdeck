<script lang="ts">
  import Licences from '../../sigils/Licences.svelte';
  import Button from '../../sparks/Button.svelte';

  type Props = { onback: () => void };
  const { onback }: Props = $props();
</script>

<main>
  <header>
    <h1>Licences</h1>
    <Button size="small" onclick={onback}>Back</Button>
  </header>
  <Licences />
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
</style>

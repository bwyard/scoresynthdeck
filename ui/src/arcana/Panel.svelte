<script lang="ts">
  import type { Snippet } from 'svelte';
  import Controls from '../sigils/Controls.svelte';
  import Pads from '../sigils/Pads.svelte';
  import Piano from '../sigils/Piano.svelte';
  import Picker from './Picker.svelte';
  import type { Session } from '../session.svelte';
  import Steps from '../sigils/Steps.svelte';
  import Transport from '../sigils/Transport.svelte';

  type Props = { session: Session; footer: Snippet };
  const { session, footer }: Props = $props();
</script>

<main>
  <section>
    <div class="left">
      <Picker {session} />
      <Controls {session} />
    </div>
    <Pads {session} />
  </section>

  <Steps {session} />
  <Transport {session} />

  <Piano {session} />
  {@render footer()}
</main>

<style>
  main {
    box-sizing: border-box;
    max-width: 1060px;
    margin: 0.5rem auto;
    padding: 1rem 1.2rem;
    display: grid;
    gap: 0.75rem;
    background: linear-gradient(#37333f, #2b2832);
    border: 2px solid #47424f;
    border-radius: 22px;
  }
  section {
    display: grid;
    grid-template-columns: 1.5fr 1fr;
    gap: 1.2rem;
    height: 330px;
  }
  .left {
    display: grid;
    grid-template-rows: minmax(0, 1fr) auto;
    gap: 0.7rem;
    min-width: 0;
    min-height: 0;
  }
</style>

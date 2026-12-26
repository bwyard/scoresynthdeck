<script lang="ts">
  import type { Coach } from './guiding.svelte';
  import GuideStep from './GuideStep.svelte';
  import { buttonsIn, findButton } from './help';

  type Props = { coach: Coach };
  const { coach }: Props = $props();
  const count = $derived(coach.guide?.steps.length ?? 0);
  const isLast = $derived(coach.at + 1 === count);

  // Lights up the buttons this step is about, until the next step.
  $effect(() => {
    const found = buttonsIn(coach.step).flatMap((name) => findButton(document, name) ?? []);
    found.forEach((button) => {
      button.dataset.pointed = '';
    });
    return () => {
      found.forEach((button) => {
        delete button.dataset.pointed;
      });
    };
  });
</script>

<aside aria-label="Step by step">
  <small>{coach.guide?.title}<br />{coach.at + 1} of {count}</small>
  <p aria-live="polite"><GuideStep step={coach.step} /></p>
  <button type="button" disabled={coach.at === 0} onclick={coach.back}>Back</button>
  {#if !isLast}<button type="button" onclick={coach.end}>Close</button>{/if}
  <button type="button" class="on" onclick={coach.next}>{isLast ? 'Done' : 'Next'}</button>
</aside>

<style>
  aside {
    display: grid;
    grid-template-columns: auto 1fr repeat(3, auto);
    align-items: center;
    gap: 0.6rem;
    min-height: 2.6rem;
  }
  small {
    color: #cfc8da;
  }
  p {
    margin: 0;
  }
  button {
    padding: 0.35rem 0.8rem;
  }
  :global([data-pointed]) {
    outline: 3px solid #fff;
    outline-offset: 2px;
  }
</style>

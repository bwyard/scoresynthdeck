<script lang="ts">
  import { CARD, type Ruler, scaleAt, SCALES, stepOf } from '../../ruler.svelte';
  import Button from '../../sparks/Button.svelte';
  import RangeBox from '../../sparks/RangeBox.svelte';

  type Props = { ruler: Ruler; ondone: () => void };
  const { ruler, ondone }: Props = $props();

  /** So many letters fit side by side, on a small card too. */
  const LETTERS = 6;

  // Only what it begins with. After that the slider says how wide it is.
  // svelte-ignore state_referenced_locally
  let step = $state(stepOf(ruler.scale ?? SCALES.usual));
  const width = $derived(scaleAt(step) * CARD.width);
</script>

<section>
  <p>Hold a bank card to your screen. Drag the slider until this card is just as large.</p>
  <div
    class="card"
    style:width="{width}px"
    style:aspect-ratio={CARD.width / CARD.height}
    style:font-size="min(1em, {width / LETTERS}px)"
  >
    Bank card
  </div>
  <div class="slider">
    <RangeBox
      label="Width of the card"
      value={step}
      text="{Math.round(width)} pixels"
      least={0}
      most={stepOf(SCALES.most)}
      onchange={(next) => {
        step = next;
      }}
    />
  </div>
  <Button
    isOn
    onclick={() => {
      ruler.keep(scaleAt(step));
      ondone();
    }}>It fits</Button
  >
</section>

<style>
  section {
    width: min(100%, 42rem);
    box-sizing: border-box;
    margin: auto;
    display: grid;
    justify-items: center;
    gap: 1rem;
    padding: 1rem;
  }
  p {
    margin: 0;
  }
  .card {
    display: grid;
    place-content: center;
    box-sizing: border-box;
    color: var(--on-accent);
    background: var(--accent);
    border-radius: 3.7% / 5.9%;
  }
  .slider {
    width: min(100%, 40rem);
  }
</style>

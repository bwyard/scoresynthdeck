<script lang="ts">
  import { CARD, type Ruler, SCALES } from '../../ruler.svelte';
  import Button from '../../sparks/Button.svelte';
  import RangeBox from '../../sparks/RangeBox.svelte';

  type Props = { ruler: Ruler; ondone: () => void };
  const { ruler, ondone }: Props = $props();

  /** How many letters would fit side by side, so that the words never make a small card larger. */
  const LETTERS = 6;

  // Only what it begins with. After that the slider says how wide it is.
  // svelte-ignore state_referenced_locally
  let width = $state(Math.round((ruler.scale ?? SCALES.usual) * CARD.width));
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
      value={width}
      least={Math.ceil(SCALES.least * CARD.width)}
      most={Math.floor(SCALES.most * CARD.width)}
      onchange={(next) => {
        width = next;
      }}
    />
  </div>
  <Button
    isOn
    onclick={() => {
      ruler.keep(width / CARD.width);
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

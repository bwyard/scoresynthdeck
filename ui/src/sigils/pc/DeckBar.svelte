<script lang="ts">
  import Button from '../../sparks/Button.svelte';

  type Props = {
    keyboards: readonly string[];
    onhelp: () => void;
    oncontrols: () => void;
    ontry: () => void;
    /** Another layout or size than at the start is shown now. */
    isTried: boolean;
    onlicences: () => void;
  };
  const { keyboards, onhelp, oncontrols, ontry, isTried, onlicences }: Props = $props();
</script>

<!-- What the deck itself does not have. -->
<footer>
  <Button size="small" isOn onclick={onhelp}>Help</Button>
  <Button size="small" title="Type numbers, and see the names on the pads" onclick={oncontrols}
    >More controls</Button
  >
  {#if keyboards.length}<span>Plugged in: {keyboards.join(', ')}</span>{/if}
  <Button size="small" isOn={isTried} onclick={ontry}>Try layouts and sizes</Button>
  <Button size="small" onclick={onlicences}>Licences</Button>
</footer>

<style>
  footer {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    align-items: center;
    gap: 0.4rem 0.8rem;
    font-size: 0.8rem;
  }
</style>

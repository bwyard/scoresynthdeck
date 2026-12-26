<script lang="ts">
  import Button from '../../sparks/Button.svelte';

  type Props = {
    keyboards: readonly string[];
    onhelp: () => void;
    onlook: () => void;
    onlicences: () => void;
  };
  const { keyboards, onhelp, onlook, onlicences }: Props = $props();
  const plugged = $derived(
    keyboards.length ? `Plugged in: ${keyboards.join(', ')}` : 'No MIDI keyboard plugged in',
  );
</script>

<footer>
  <Button size="small" isOn onclick={onhelp}>Help</Button>
  <span
    >To change a pad or the piano, play it first. Then pick a sound, or tap steps to make a beat.</span
  >
  <span>{plugged}</span>
  <Button size="small" onclick={onlicences}>Licences</Button>
  <Button size="small" onclick={onlook}>See the real deck</Button>
</footer>

<style>
  footer {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 1rem;
    font-size: 0.75rem;
    color: #cfc8da;
  }
  footer > :global(button) {
    flex: none;
  }
</style>

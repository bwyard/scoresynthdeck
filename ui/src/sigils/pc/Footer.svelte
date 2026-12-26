<script lang="ts">
  import Button from '../../sparks/Button.svelte';

  type Props = {
    keyboards: readonly string[];
    /** What the keys do now. */
    tip: string;
    onhelp: () => void;
    onlook: () => void;
    onlicences: () => void;
  };
  const { keyboards, tip, onhelp, onlook, onlicences }: Props = $props();
  const plugged = $derived(
    keyboards.length ? `Plugged in: ${keyboards.join(', ')}` : 'No MIDI keyboard plugged in',
  );
</script>

<footer>
  <Button size="small" isOn onclick={onhelp}>Help</Button>
  <span>{tip}</span>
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

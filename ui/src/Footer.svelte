<script lang="ts">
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
  <button type="button" class="on" onclick={onhelp}>Help</button>
  <span
    >To change a pad or the piano, play it first. Then pick a sound, or tap steps to make a beat.</span
  >
  <span>{plugged}</span>
  <button type="button" onclick={onlicences}>Licences</button>
  <button type="button" onclick={onlook}>See the real deck</button>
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
  button {
    flex: none;
    padding: 0.2rem 0.6rem;
  }
</style>

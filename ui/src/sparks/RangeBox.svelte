<script lang="ts">
  type Props = {
    label: string;
    value: number;
    least: number;
    most: number;
    /** The value in words, when the number says nothing. */
    text?: string;
    onchange: (value: number) => void;
  };
  const { label, value, least, most, text, onchange }: Props = $props();
</script>

<input
  type="range"
  aria-label={label}
  aria-valuetext={text}
  min={least}
  max={most}
  {value}
  onkeydown={(event) => {
    if (event.key.startsWith('Arrow')) event.stopPropagation();
  }}
  oninput={(event) => {
    onchange(event.currentTarget.valueAsNumber);
  }}
/>

<style>
  input {
    width: 100%;
    margin: 0;
    accent-color: var(--accent);
  }
</style>

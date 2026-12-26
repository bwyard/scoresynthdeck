<script lang="ts">
  import type { HTMLInputAttributes } from 'svelte/elements';

  type Props = Omit<HTMLInputAttributes, 'class' | 'onchange' | 'type'> & {
    label: string;
    value: string;
    onchange: (value: string) => void;
  };
  const { label, value, onchange, ...rest }: Props = $props();
</script>

<!-- The screen has letters of its own to tap, so no other keyboard has to come up. -->
<input
  {...rest}
  type="text"
  inputmode="none"
  autocomplete="off"
  spellcheck="false"
  aria-label={label}
  {value}
  onkeydown={(event) => {
    // What is typed here plays no keys or pads.
    event.stopPropagation();
    if (event.key === 'Enter' || event.key === 'Escape') event.currentTarget.blur();
  }}
  oninput={(event) => {
    onchange(event.currentTarget.value);
  }}
/>

<style>
  input {
    box-sizing: border-box;
    width: 100%;
    min-width: 0;
    padding: 0 0.7rem;
    font: inherit;
    font-size: 1.1rem;
    color: inherit;
    background: #0c1412;
    border: 1px solid #6a6375;
    border-radius: 9px;
    user-select: text;
  }
  input::placeholder {
    color: #b3abbf;
  }
</style>

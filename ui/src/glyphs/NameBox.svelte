<script module lang="ts">
  export const NAME_IT = 'Tap the letters, or type';
</script>

<script lang="ts">
  import Button from '../sparks/Button.svelte';
  import TextBox from '../sparks/TextBox.svelte';
  import Letters from './Letters.svelte';

  type Props = {
    label: string;
    /** What it is called now. */
    name?: string;
    /** How many letters it can have. */
    longest?: number;
    /** What the button says that takes the name. */
    done: string;
    ondone: (name: string) => void;
    onback: () => void;
  };
  /** A name to type, also without a keyboard. */
  const { label, name = '', longest = 40, done, ondone, onback }: Props = $props();
  let text = $derived(name);
  const isEmpty = $derived(text.trim() === '');
</script>

<div role="group" aria-label="Type a name">
  <span>
    <TextBox
      {label}
      placeholder={label}
      maxlength={longest}
      value={text}
      onchange={(next) => {
        text = next;
      }}
      {@attach (box: HTMLInputElement) => {
        // Typing plays keys and pads until this has it.
        box.focus();
      }}
    />
    <Button
      size="tight"
      disabled={isEmpty}
      onclick={() => {
        ondone(text.trim());
      }}>{done}</Button
    >
    <Button size="tight" onclick={onback}>Back</Button>
  </span>
  <Letters
    {text}
    isName
    onchange={(next) => {
      text = [...next].slice(0, longest).join('');
    }}
  />
</div>

<style>
  div {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    gap: 0.4em;
    min-height: 0;
    /* Drawn over the edge below, where the web view of Linux leaves a piece of the last page. */
    background: var(--ground);
    box-shadow: 0 0.65rem var(--ground);
  }
  span {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto auto;
    gap: 0.4em;
  }
</style>

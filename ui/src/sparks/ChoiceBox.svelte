<script lang="ts">
  type Props = {
    label: string;
    /** `at` says which one it is, when they are not in their own order. */
    choices: readonly { readonly name: string; readonly at?: number }[];
    at: number;
    onchange: (at: number) => void;
  };
  const { label, choices, at, onchange }: Props = $props();
</script>

<select
  aria-label={label}
  value={at}
  onkeydown={(event) => {
    event.stopPropagation();
  }}
  onchange={(event) => {
    onchange(Number(event.currentTarget.value));
    // It shows what is chosen, and that can stay the same when something does not work.
    event.currentTarget.value = String(at);
    // So that the computer keys play the piano again.
    event.currentTarget.blur();
  }}
>
  {#each choices as { name, at: own }, place (own ?? place)}
    <option value={own ?? place}>{name}</option>
  {/each}
</select>

<style>
  select {
    appearance: none;
    max-width: 100%;
    padding: 0 1.3em 0 0.3rem;
    font: inherit;
    color: inherit;
    text-overflow: ellipsis;
    /* A small arrow down, drawn as two triangles. */
    background:
      linear-gradient(45deg, transparent 50%, currentColor 50%) right 0.65em center / 0.35em 0.35em
        no-repeat,
      linear-gradient(-45deg, transparent 50%, currentColor 50%) right 0.3em center / 0.35em 0.35em
        no-repeat,
      var(--button);
    border: 1px solid #6a6375;
    border-radius: 5px;
  }
</style>

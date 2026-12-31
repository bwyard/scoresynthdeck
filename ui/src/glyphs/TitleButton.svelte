<script lang="ts">
  type Props = {
    name: string;
    opens: string;
    onclick: () => unknown;
    colour?: string | undefined;
    isPlaying?: boolean;
    hasList?: boolean;
    isTight?: boolean;
  };
  const {
    name,
    opens,
    onclick,
    colour,
    isPlaying = false,
    hasList = false,
    isTight = false,
  }: Props = $props();
  const mostOnOneLine = $derived(isTight ? 9 : 16);
</script>

<button
  type="button"
  class={{ long: name.length > mostOnOneLine }}
  aria-label="{opens}, {name}"
  onclick={() => onclick()}
>
  <strong style:color={colour} class={{ playing: isPlaying }}
    >{name}{#if hasList}<span aria-hidden="true">&nbsp;▾</span>{/if}</strong
  >
</button>

<style>
  button[type] {
    flex: 0 1 auto;
    min-width: 44px;
    padding: 0;
    overflow: hidden;
    background: none;
    border: 0;
    box-shadow: none;
  }
  strong {
    display: block;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    padding: 0 0.3rem;
    border-radius: 6px;
    font-size: 1.4rem;
    line-height: 1.35;
  }
  .long {
    min-width: min-content;
    max-width: 10.5rem;
  }
  .long > strong {
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    font-size: 1.1rem;
    line-height: 1.2;
    white-space: normal;
  }
  .playing {
    outline: 2px solid currentColor;
    outline-offset: -2px;
  }
  span {
    opacity: 0.7;
  }
</style>

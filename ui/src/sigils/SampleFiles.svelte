<script lang="ts">
  import Waveform from '../glyphs/Waveform.svelte';
  import Where from '../glyphs/Where.svelte';
  import { friendly, secondsText, sizeText } from '../samples';
  import type { Session } from '../session.svelte';
  import Button from '../sparks/Button.svelte';
  import Scroll from '../sparks/Scroll.svelte';
  import { capital } from '../paths';
  import { partName, PIANO } from '../parts';

  type Props = { session: Session };
  const { session }: Props = $props();
  const { sampling } = $derived(session);
  const { folder, tried } = $derived(sampling);
  const who = $derived(capital(partName(session.selected)));
  /** What is not in the list, in words. */
  const left = $derived(
    [
      folder?.more ? `${String(folder.more)} more are not shown.` : '',
      folder?.others
        ? `${String(folder.others)} other sound ${folder.others === 1 ? 'file' : 'files'} can't be opened. Only WAV, MP3, FLAC and AIFF can.`
        : '',
    ]
      .filter(Boolean)
      .join(' '),
  );
</script>

<div class="page">
  <Where news={session.news} path={[who, 'Open a sample']} next="Touch a file to hear it">
    <Button onclick={() => session.show('sampler')}>◀ Sampler</Button>
  </Where>
  <section>
    <nav aria-label="Places">
      <Scroll>
        {#each sampling.begins as { name, path } (path)}
          <Button
            size="tight"
            isLeft
            isOn={folder?.path === path}
            aria-current={folder?.path === path ? 'true' : undefined}
            onclick={() => sampling.openFolder(path)}>{name}</Button
          >
        {/each}
      </Scroll>
    </nav>
    {#key folder?.path}
      <div class="files" role="group" aria-label={`Files in ${folder?.name ?? '...'}`}>
        <Scroll>
          {#if folder?.up}
            {const up = $derived(folder.up)}
            <Button size="tight" isLeft onclick={() => sampling.openFolder(up)}
              >◀ Out of {folder.name}</Button
            >
          {/if}
          {#each folder?.entries ?? [] as { name, path, isFile, bytes } (path)}
            {#if isFile}
              <Button
                size="tight"
                isLeft
                isOn={tried?.path === path}
                aria-pressed={tried?.path === path}
                onclick={() => sampling.tryFile(path, name)}
                ><span class="file"
                  ><span>{friendly(name)}</span><small>{sizeText(bytes)}</small></span
                ></Button
              >
            {:else}
              <Button size="tight" isLeft onclick={() => sampling.openFolder(path)}>{name} ▸</Button
              >
            {/if}
          {:else}
            <p>No sound files to open here</p>
          {/each}
        </Scroll>
      </div>
    {/key}
  </section>
  <!-- Below the list and not in it, so that it is always whole. -->
  {#if left}<p class="left">{left}</p>{/if}
  {#if tried}
    <footer role="group" aria-label="Bottom bar">
      <Waveform label="How the file looks" outline={tried.outline} />
      <span>{secondsText(tried.seconds)}</span>
      <Button
        disabled={sampling.isBusy}
        onclick={async () => {
          if (await sampling.useTried()) await session.show('sample');
        }}
        >Use it for {session.selected === PIANO ? 'the piano' : partName(session.selected)}</Button
      >
    </footer>
  {/if}
</div>

<style>
  .page {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    grid-template-columns: minmax(0, 1fr);
    gap: var(--gap);
    min-height: 0;
  }
  section {
    display: grid;
    grid-template-columns: 5fr 11fr;
    gap: 0.7em;
    min-height: 0;
  }
  nav,
  .files {
    display: grid;
    min-width: 0;
    min-height: 0;
  }
  .file {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    gap: 0.6em;
  }
  .file span {
    min-width: 0;
    overflow-wrap: anywhere;
  }
  small {
    font-size: 0.9em;
    white-space: nowrap;
  }
  p {
    margin: 0;
    padding: 0.4em 0.6em;
  }
  .left {
    padding: 0;
    font-size: 0.9em;
    line-height: 1.2;
    text-align: right;
  }
  footer {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto auto;
    align-items: center;
    gap: 0.6em;
    height: var(--big);
  }
</style>

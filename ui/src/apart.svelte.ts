import type { Deck } from './deck';
import type { LayerApart } from './types/LayerApart';
import { createNewest } from './turns';
import type { ExportedApart } from './types/ExportedApart';
import type { Song } from './types/Song';

type Around = {
  readonly deck: Pick<Deck, 'layersApart' | 'exportApart' | 'stopApart'>;
  readonly say: (message: string) => void;
  readonly look: () => Promise<unknown>;
};

export const filesText = (count: number) => `${String(count)} ${count === 1 ? 'file' : 'files'}`;

export const exportedText = ({ folder, files, leftOut }: ExportedApart) => {
  const made = `${filesText(files)} in Music, Synth Deck, in the folder ${folder}.`;
  return leftOut.length > 0 ? `${made} Not heard, so left out: ${leftOut.join('; ')}.` : made;
};

export const createApart = ({ deck, say, look }: Around) => {
  let isWhole = $state(true);
  let layers = $state.raw<readonly LayerApart[]>([]);
  let progress = $state.raw<readonly [at: number, of: number] | null>(null);
  let result = $state('');
  const ask = createNewest();

  /** `_song` makes whoever asks do it again when the song changes. */
  const refresh = async (_song?: Song) => {
    const isWanted = ask();
    const next = await deck.layersApart(isWhole);
    // Somebody may have asked for something else meanwhile.
    if (isWanted()) layers = next;
  };
  const make = async () => {
    progress = [0, layers.filter(({ isOff }) => !isOff).length];
    result = '';
    await deck.exportApart(isWhole).then(
      (exported) => {
        result = exportedText(exported);
        say(`${filesText(exported.files)} ready`);
      },
      (problem: unknown) => {
        say(`No files: ${String(problem)}`);
      },
    );
    progress = null;
    await look();
  };

  return {
    get isWhole() {
      return isWhole;
    },
    get layers() {
      return layers;
    },
    get count() {
      return layers.filter(({ isOff }) => !isOff).length;
    },
    get progress() {
      return progress;
    },
    get result() {
      return result;
    },
    refresh,
    setWhole: (next: boolean) => {
      isWhole = next;
      result = '';
      return refresh();
    },
    toggle: () => {
      if (!progress) return make();
      deck.stopApart();
      say('It stops after this file');
      return undefined;
    },
    reach: (next: readonly [at: number, of: number]) => {
      if (progress) progress = next;
    },
  };
};

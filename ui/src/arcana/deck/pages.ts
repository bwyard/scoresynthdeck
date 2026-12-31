import type { Component } from 'svelte';
import type { Command } from '../../commands';
import { SAMPLE_PAGES } from '../../samples';
import type { Session } from '../../session.svelte';
import type { Side } from '../../sides';
import BeatMore from '../../sigils/BeatMore.svelte';
import BuildMore from '../../sigils/BuildMore.svelte';
import ButtonSettings from '../../sigils/ButtonSettings.svelte';
import ChopPage from '../../sigils/ChopPage.svelte';
import ClickSettings from '../../sigils/ClickSettings.svelte';
import GearSettings from '../../sigils/GearSettings.svelte';
import GridMore from '../../sigils/GridMore.svelte';
import KitsPage from '../../sigils/KitsPage.svelte';
import LicenceSettings from '../../sigils/LicenceSettings.svelte';
import LiveSettings from '../../sigils/LiveSettings.svelte';
import LooksSettings from '../../sigils/LooksSettings.svelte';
import MidiSettings from '../../sigils/MidiSettings.svelte';
import NewsSettings from '../../sigils/NewsSettings.svelte';
import NotesMore from '../../sigils/NotesMore.svelte';
import PadSettings from '../../sigils/PadSettings.svelte';
import RecordPage from '../../sigils/RecordPage.svelte';
import SampleFiles from '../../sigils/SampleFiles.svelte';
import SamplePage from '../../sigils/SamplePage.svelte';
import ShowSettings from '../../sigils/ShowSettings.svelte';
import ShowsSettings from '../../sigils/ShowsSettings.svelte';
import Sounds from '../../sigils/Sounds.svelte';
import StopsPage from '../../sigils/StopsPage.svelte';
import TappingSettings from '../../sigils/TappingSettings.svelte';
import DeckApart from './DeckApart.svelte';
import DeckBeat from './DeckBeat.svelte';
import DeckBuild from './DeckBuild.svelte';
import DeckEasy from './DeckEasy.svelte';
import DeckGrid from './DeckGrid.svelte';
import DeckGroups from './DeckGroups.svelte';
import DeckHelp from './DeckHelp.svelte';
import DeckLayers from './DeckLayers.svelte';
import DeckLoops from './DeckLoops.svelte';
import DeckMain from './DeckMain.svelte';
import DeckMixer from './DeckMixer.svelte';
import DeckPull from './DeckPull.svelte';
import DeckSettings from './DeckSettings.svelte';
import DeckSlowMove from './DeckSlowMove.svelte';
import DeckSongs from './DeckSongs.svelte';
import DeckSteps from './DeckSteps.svelte';
import DeckTheremin from './DeckTheremin.svelte';

export type Page = Component<{ session: Session }>;

export const PAGES: Readonly<Record<Side, Page>> = {
  pads: DeckMain,
  beat: DeckBeat,
  grid: DeckGrid,
  steps: DeckSteps,
  layers: DeckLayers,
  sweep: DeckSlowMove,
  loops: DeckLoops,
  pull: DeckPull,
  sounds: Sounds,
  songs: DeckSongs,
  apart: DeckApart,
  build: DeckBuild,
  settings: DeckSettings,
  help: DeckHelp,
  theremin: DeckTheremin,
  easy: DeckEasy,
  groups: DeckGroups,
  mixer: DeckMixer,
  gear: GearSettings,
  looks: LooksSettings,
  pad: PadSettings,
  buttons: ButtonSettings,
  news: NewsSettings,
  licences: LicenceSettings,
  midi: MidiSettings,
  live: LiveSettings,
  show: ShowSettings,
  tapping: TappingSettings,
  shows: ShowsSettings,
  clicks: ClickSettings,
  files: SampleFiles,
  record: RecordPage,
  sample: SamplePage,
  stops: StopsPage,
  kits: KitsPage,
  chop: ChopPage,
};

export const MORE: Partial<Readonly<Record<Side, Page>>> = {
  grid: GridMore,
  beat: BeatMore,
  build: BuildMore,
  steps: NotesMore,
};

export const TABS: readonly { readonly side: Side; readonly command: Command }[] = [
  { side: 'pads', command: 'back' },
  { side: 'grid', command: 'beat' },
  { side: 'sounds', command: 'sounds' },
  { side: 'songs', command: 'songs' },
  { side: 'build', command: 'build' },
  { side: 'settings', command: 'settings' },
  { side: 'help', command: 'help' },
];

const TAB_OF: Partial<Readonly<Record<Side, Side>>> = {
  beat: 'grid',
  steps: 'build',
  layers: 'build',
  sweep: 'build',
  loops: 'build',
  pull: 'build',
  apart: 'songs',
};
export const tabOf = (side: Side) =>
  SAMPLE_PAGES.includes(side) ? 'sounds' : (TAB_OF[side] ?? side);

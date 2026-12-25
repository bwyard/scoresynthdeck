import { mount } from 'svelte';
import './app.css';
import App from './App.svelte';
import { deck } from './deck';
import { createSession } from './session.svelte';

const target = document.getElementById('app');
if (target) mount(App, { target, props: { session: createSession(deck, localStorage) } });

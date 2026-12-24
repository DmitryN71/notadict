import './old';
import { mount } from 'svelte';
import { ready } from './lib/i18n';
import './app.css';
import './lib/touch';

// The app is not even read before its texts are there: some are needed at once.
void ready.then(() => import('./App.svelte')).then(({ default: App }) => mount(App, { target: document.getElementById('app')! }));

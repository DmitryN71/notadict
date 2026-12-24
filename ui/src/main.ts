import './old';
import { mount } from 'svelte';
import App from './App.svelte';
import './app.css';
import './lib/touch';

mount(App, { target: document.getElementById('app')! });

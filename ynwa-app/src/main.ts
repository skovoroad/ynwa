import { mount } from 'svelte';
import App from './App.svelte';
import './styles/tokens.css';
import './styles/components.css';
import './styles/screens.css';
import './styles/team-picker.css';
import './styles/match.css';
import './styles/editor.css';

const target = document.getElementById('app')!;

mount(App, { target });

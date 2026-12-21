import { mount } from 'svelte';
import App from './App.svelte';
import './styles/tokens.css';
import './styles/components.css';
import './styles/screens.css';

const target = document.getElementById('app')!;

mount(App, { target });

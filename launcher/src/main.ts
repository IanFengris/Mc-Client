import { mount } from 'svelte';
import App from './App.svelte';
import './app.css';

export default mount(App, { target: document.getElementById('app')! });

// No browser menu (Back, Reload, …). Text fields keep theirs for copy and paste.
document.addEventListener('contextmenu', (event) => {
  if (!(event.target as Element).closest('input, textarea')) event.preventDefault();
});

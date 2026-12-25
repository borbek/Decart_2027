import { mount } from 'svelte';
import './app.css';
import App from './App.svelte';

// Статическая заставка из index.html: дальше её сменяет оверлей App «Загрузка…».
document.getElementById('boot')?.remove();

const app = mount(App, { target: document.getElementById('app')! });

export default app;

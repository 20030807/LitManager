import React from 'react';
import ReactDOM from 'react-dom/client';
import './styles/tokens.css';
import './styles/glass.css';
import './styles/layout.css';
import App from './App';
import { isTauriEnv } from './api';

if (!isTauriEnv() && 'serviceWorker' in navigator) {
  window.addEventListener('load', () => {
    navigator.serviceWorker.register('/sw.js').catch(() => {
      // ignore SW registration failure on non-https LAN
    });
  });
}

ReactDOM.createRoot(document.getElementById('root')!).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>
);

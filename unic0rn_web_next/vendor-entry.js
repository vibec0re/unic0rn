// EXTERNAL DEPS ONLY - XTerm.js
import { Terminal } from 'xterm';
import { FitAddon } from 'xterm-addon-fit';
import { WebglAddon } from 'xterm-addon-webgl';
import { SearchAddon } from 'xterm-addon-search';
import { Unicode11Addon } from 'xterm-addon-unicode11';

// CSS imports
import 'xterm/css/xterm.css';
import 'bootstrap/dist/css/bootstrap.min.css';
import 'bootstrap-icons/font/bootstrap-icons.css';

// Export to window for global access - matching expected structure
window.Terminal = Terminal;
// Addons need to be wrapped to match xterm's CDN structure
window.FitAddon = { FitAddon: FitAddon };
window.WebglAddon = { WebglAddon: WebglAddon };
window.SearchAddon = { SearchAddon: SearchAddon };
window.Unicode11Addon = { Unicode11Addon: Unicode11Addon };

// Log success
console.log('✅ Vendor libs loaded:', {
  Terminal: !!Terminal,
  FitAddon: !!FitAddon,
  WebglAddon: !!WebglAddon,
  SearchAddon: !!SearchAddon,
  Unicode11Addon: !!Unicode11Addon,
});

console.log('🦄 UN1C0RN VENDOR BUNDLE v1.0 - FULLY OFFLINE! 💫');
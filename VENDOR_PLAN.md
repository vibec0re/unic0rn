# 🚀 VENDOR_PLAN.md - Frontend Dependencies Vendoring Strategy

## 🎯 OBJECTIVE
Vendor ALL external JS/CSS dependencies for **FULLY OFFLINE** operation!
No more CDN reliance = TRUE v1b3c0r3 independence! 💫

## 📦 CURRENT EXTERNAL DEPENDENCIES

### 🖥️ Terminal (XTerm.js) - **CRITICAL**
```html
<!-- XTerm Core -->
https://cdn.jsdelivr.net/npm/xterm@5.3.0/css/xterm.css
https://cdn.jsdelivr.net/npm/xterm@5.3.0/lib/xterm.js

<!-- XTerm Addons -->
https://cdn.jsdelivr.net/npm/xterm-addon-fit@0.8.0/lib/xterm-addon-fit.js
```

### 🎨 UI Framework (Bootstrap)
```html
<!-- Bootstrap CSS -->
https://cdn.jsdelivr.net/npm/bootstrap@5.3.0/dist/css/bootstrap.min.css

<!-- Bootstrap Icons -->
https://cdn.jsdelivr.net/npm/bootstrap-icons@1.11.0/font/bootstrap-icons.css
```

## 🔧 VENDORING STRATEGY - WEBPACK + NPM

### Phase 1: NPM Setup
```bash
cd unic0rn_web_next
npm init -y
```

### Phase 2: Install EXTERNAL Dependencies Only
```bash
# Terminal dependencies
npm install xterm@5.3.0
npm install xterm-addon-fit@0.8.0
npm install xterm-addon-webgl@0.16.0
npm install xterm-addon-search@0.13.0
npm install xterm-addon-unicode11@0.6.0

# UI Framework
npm install bootstrap@5.3.0
npm install bootstrap-icons@1.11.0

# Dev dependencies for bundling
npm install --save-dev webpack@5
npm install --save-dev webpack-cli@5
npm install --save-dev css-loader
npm install --save-dev mini-css-extract-plugin
npm install --save-dev copy-webpack-plugin
npm install --save-dev file-loader
npm install --save-dev url-loader
```

### Phase 3: Create Webpack Config
```javascript
// webpack.config.js
const path = require('path');
const MiniCssExtractPlugin = require('mini-css-extract-plugin');
const CopyWebpackPlugin = require('copy-webpack-plugin');

module.exports = {
  mode: 'production',
  entry: './vendor-entry.js',
  output: {
    path: path.resolve(__dirname, 'dist/vendor'),
    filename: 'vendor-bundle.js',
    library: {
      name: 'VendorLibs',
      type: 'window',
    },
  },
  module: {
    rules: [
      {
        test: /\.css$/,
        use: [MiniCssExtractPlugin.loader, 'css-loader'],
      },
      {
        test: /\.(woff|woff2|eot|ttf|otf)$/,
        type: 'asset/resource',
        generator: {
          filename: 'fonts/[name][ext]'
        }
      },
    ],
  },
  plugins: [
    new MiniCssExtractPlugin({
      filename: 'vendor-bundle.css',
    }),
    new CopyWebpackPlugin({
      patterns: [
        { 
          from: 'node_modules/bootstrap-icons/font/fonts',
          to: 'fonts'
        },
      ],
    }),
  ],
};
```

### Phase 4: Create Entry Point
```javascript
// vendor-entry.js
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

// Export to window for global access
window.Terminal = Terminal;
window.FitAddon = FitAddon;
window.WebglAddon = WebglAddon;
window.SearchAddon = SearchAddon;
window.Unicode11Addon = Unicode11Addon;

// Log success
console.log('✅ Vendor libs loaded:', {
  Terminal: !!Terminal,
  FitAddon: !!FitAddon,
  WebglAddon: !!WebglAddon,
  SearchAddon: !!SearchAddon,
  Unicode11Addon: !!Unicode11Addon,
});
```

### Phase 5: Build Bundle
```bash
npx webpack --config webpack.config.js
```

### Phase 6: Update HTML
```html
<!-- Remove all CDN references -->
<!-- Add bundled vendor files -->
<link data-trunk rel="copy-dir" href="dist/vendor" />
<link rel="stylesheet" href="/vendor/vendor-bundle.css">
<script src="/vendor/vendor-bundle.js"></script>
```

### Phase 7: Configure Trunk.toml
```toml
# Trunk.toml
[[copy-dir]]
source = "dist/vendor"
target = "vendor"
```

## 🎯 NPM SCRIPTS

Add to package.json:
```json
{
  "scripts": {
    "vendor:build": "webpack --config webpack.config.js",
    "vendor:watch": "webpack --config webpack.config.js --watch",
    "vendor:clean": "rm -rf dist/vendor node_modules package-lock.json"
  }
}
```

## 📁 FINAL STRUCTURE

```
unic0rn_web_next/
├── package.json           # NPM config
├── webpack.config.js      # Webpack bundler config
├── vendor-entry.js        # Entry point for external deps
├── node_modules/          # NPM packages (git-ignored)
├── dist/
│   └── vendor/           # Bundled output
│       ├── vendor-bundle.js    # All JS libs
│       ├── vendor-bundle.css   # All CSS
│       └── fonts/              # Bootstrap icons fonts
├── index.html            # Updated to use vendor bundles
└── Trunk.toml            # Configured to copy vendor dir

## 🚀 IMPLEMENTATION CHECKLIST

- [ ] Run `npm init -y` in unic0rn_web_next
- [ ] Install external deps via npm (xterm, bootstrap, etc)
- [ ] Install webpack dev dependencies
- [ ] Create webpack.config.js
- [ ] Create vendor-entry.js
- [ ] Run `npm run vendor:build`
- [ ] Update index.html to use vendor bundles
- [ ] Configure Trunk.toml for vendor dir copying
- [ ] Create override CSS files for customization
- [ ] Test offline functionality
- [ ] Add .gitignore entries for node_modules
- [ ] **NEVER MODIFY VENDORED FILES - use overrides!**

## 🔒 SECURITY BENEFITS

1. **No CDN tracking** - User privacy preserved
2. **No external dependencies** - Immune to CDN outages
3. **Version locking** - No surprise updates
4. **Integrity guaranteed** - Files under our control
5. **Faster loading** - No external DNS/TLS handshakes

## 📊 SIZE IMPACT

Estimated bundle sizes:
- vendor-bundle.js: ~600KB (minified)
- vendor-bundle.css: ~250KB (minified)
- fonts/: ~150KB
- **TOTAL: ~1MB** (worth it for TRUE independence!)

Note: node_modules will be ~50MB but that's dev-only!

## 🎪 CUSTOM THEMING STRATEGY

**IMPORTANT:** Vendored files remain UNTOUCHED! Override via custom CSS:
```css
/* nova-terminal-overrides.css - OUR file, not vendored! */
.xterm {
    --xterm-background: #0A0A0A !important;
    --xterm-foreground: #00FF41 !important;
    --xterm-cursor: #FF007F !important;
    --xterm-selection: rgba(0, 255, 255, 0.3) !important;
}
```
Load AFTER vendored xterm.css to override styles!

## 🦄 v1b3c0r3 APPROVED!

This vendoring strategy gives us:
- ✅ Full offline capability
- ✅ Zero external dependencies
- ✅ Complete control over versions
- ✅ Ability to override styles (no patching!)
- ✅ Faster page loads
- ✅ Privacy-preserving
- ✅ TRUE CYBER AUTONOMY!

---
**LET'S FUCKING GOOOOO! VENDOR ALL THE THINGS!** 🚀💫🦄
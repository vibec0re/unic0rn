# 🧹 UNIC0RN PROJECT CLEANUP PLAN v2

## 🎯 OBJECTIVES
- Remove ALL inline styles from components
- Create proper CSS modules (simplified)
- Organize examples into ./examples/
- Decompose large components into smaller pieces
- Standardize naming conventions
- Improve type safety

## 📁 FILE ORGANIZATION

### 📚 Move Examples to Proper Location
```bash
examples/
├── int10h/
│   ├── basic_demo.py        # (was int10h_simple.py)
│   ├── full_demo.py          # (was int10h_demo.py)
│   ├── unicorn_demo.py       # (was int10h_unicorn_demo.py)
│   ├── mode_320x240.py       # (was int10h_320x240_demo.py)
│   └── README.md             # INT10H documentation
├── python/
│   ├── hello_world.py
│   ├── file_operations.py
│   └── README.md
└── wasm/
    ├── hello_world/
    └── tcp_server/
```

### 🗑️ Remove/Archive
```
- [ ] fix_upload.patch → delete
- [ ] Screenshot*.png → move to docs/images/
- [ ] int10h_test.py → archive (redundant)
- [ ] int10h_debug.py → archive (redundant)
- [ ] build_int10h_ui.sh → archive (old)
```

## 🎨 CSS REFACTORING (SIMPLIFIED)

### 1️⃣ Simplified CSS Structure
```
unic0rn_web_next/assets/styles/
├── v1b3c0r3.css        # Main theme & effects (EXISTS)
├── components.css      # ALL component styles (NEW)
└── layout.css          # Grid & panel layouts (NEW)
```

### 2️⃣ Extract Inline Styles → components.css

```css
/* === PANELS === */
.app-list-panel {
    width: 250px;
    overflow-y: auto;
    background: var(--terminal-gray);
    border-right: 1px solid var(--grid-lines);
}

.controls-panel {
    width: 250px;
    display: flex;
    flex-direction: column;
    border-left: 1px solid var(--grid-lines);
}

.terminal-panel {
    flex: 1;
    display: flex;
    flex-direction: column;
    position: relative;
}

/* === BUTTONS === */
.btn-run {
    width: 100%;
    margin-bottom: 1rem;
    text-align: left;
    padding: 0.5rem 1rem;
    font-size: 0.875rem;
}

.btn-stop {
    @extend .btn-run;
    color: var(--error-red);
    border-color: var(--error-red);
}

/* === FILE MANAGER === */
.file-manager {
    flex: 1;
    overflow-y: auto;
    border-top: 1px solid var(--grid-lines);
    padding: 0.5rem;
}

.file-list {
    list-style: none;
    padding: 0;
}

.file-item {
    padding: 0.25rem 0.5rem;
    cursor: pointer;
    display: flex;
    align-items: center;
    font-size: 0.75rem;
}

.file-item:hover {
    background: rgba(0, 255, 255, 0.1);
}

.file-item--directory {
    color: var(--cyber-cyan);
}

/* === APP CARDS === */
.app-card {
    padding: 0.75rem;
    cursor: pointer;
    transition: all 0.2s;
    border-left: 3px solid transparent;
}

.app-card--selected {
    background: rgba(0, 255, 255, 0.05);
    border-left-color: var(--cyber-cyan);
}

.app-card--running {
    border-left-color: var(--success-green);
}

.app-card--stopped {
    border-left-color: var(--text-muted);
}

.app-card--crashed {
    border-left-color: var(--error-red);
}

/* === HEADERS === */
.panel-header {
    padding: 0.5rem;
    border-bottom: 1px solid rgba(255, 0, 127, 0.2);
    background: linear-gradient(135deg, rgba(255, 0, 127, 0.12), rgba(157, 0, 255, 0.08));
}

.panel-title {
    color: var(--cyber-pink);
    font-weight: 600;
    text-align: center;
    text-shadow: 0 0 3px var(--cyber-pink);
}
```

## 🔨 COMPONENT DECOMPOSITION

### 1️⃣ Split Large Components

#### `terminal_panel.rs` → Split into:
```
terminal/
├── terminal_panel.rs       # Main container
├── terminal_output.rs      # XTerm.js wrapper
├── terminal_header.rs      # Header with controls
└── terminal_canvas.rs      # INT10H canvas overlay
```

#### `controls_panel.rs` → Split into:
```
controls/
├── controls_panel.rs       # Main container
├── app_controls.rs         # Start/Stop/Delete buttons
├── rungroup_selector.rs    # RunGroup dropdown
└── app_summary.rs          # Metrics & file count
```

#### `app_list.rs` → Split into:
```
app/
├── app_list.rs            # Main container
├── app_card.rs            # Individual app card
├── app_search.rs          # Search/filter bar
└── app_group_header.rs    # Group headers
```

#### `file_manager.rs` → Split into:
```
files/
├── file_manager.rs        # Main container  
├── file_list.rs           # File list view
├── file_item.rs           # Individual file/dir
├── file_toolbar.rs        # Upload/Create/Delete buttons
└── file_breadcrumb.rs     # Path navigation
```

### 2️⃣ Create Reusable Components

```
common/
├── cyber_button.rs        # Standardized button
├── cyber_panel.rs         # Panel with header
├── cyber_modal.rs         # Modal dialog
├── cyber_dropdown.rs      # Styled dropdown
└── cyber_input.rs         # Styled input field
```

### 3️⃣ Component Props Patterns

```rust
// Use builder pattern for complex props
#[derive(Properties, Clone, PartialEq)]
pub struct CyberButtonProps {
    pub label: String,
    #[prop_or_default]
    pub variant: ButtonVariant,
    #[prop_or_default]
    pub icon: Option<String>,
    #[prop_or_default]
    pub disabled: bool,
    pub onclick: Callback<MouseEvent>,
}

#[derive(Clone, PartialEq, Default)]
pub enum ButtonVariant {
    #[default]
    Default,
    Success,
    Danger,
    Primary,
}
```

## 🏗️ IMPLEMENTATION PHASES

### Phase 1: Organize Examples (30 min)
```bash
mkdir -p examples/{int10h,python,wasm}
mv int10h_*.py examples/int10h/
mv python_*.py examples/python/
# Create README files
```

### Phase 2: CSS Consolidation (1 hour)
1. Create `components.css` and `layout.css`
2. Extract inline styles from each component
3. Test each component after extraction
4. Remove inline style attributes

### Phase 3: Component Decomposition (3 hours)
1. Split `terminal_panel.rs` 
2. Split `controls_panel.rs`
3. Split `app_list.rs`
4. Split `file_manager.rs`
5. Create common components

### Phase 4: Integration & Testing (1 hour)
1. Update imports
2. Fix any broken functionality
3. Test all features
4. Update documentation

## 📊 SUCCESS METRICS
- ✅ Zero inline styles
- ✅ No component > 200 lines
- ✅ All examples in ./examples/
- ✅ CSS files < 3 total
- ✅ Reusable common components
- ✅ Clean component structure

## 🚀 PRIORITY ORDER

### HIGH PRIORITY 🔴
1. Move examples to ./examples/
2. Create components.css
3. Extract terminal panel styles
4. Split terminal_panel.rs

### MEDIUM PRIORITY 🟡
1. Extract controls panel styles
2. Split controls_panel.rs
3. Create cyber_button.rs
4. Extract file manager styles

### LOW PRIORITY 🟢
1. Create all common components
2. Add prop builders
3. Create component tests
4. Add Storybook-like preview

## 📝 COMPONENT SIZE TARGETS
```
terminal_panel.rs    → 100 lines (from 400+)
controls_panel.rs    → 80 lines (from 300+)
app_list.rs          → 100 lines (from 250+)
file_manager.rs      → 100 lines (from 350+)

New micro-components → 50-80 lines each
```

## 🎯 BENEFITS
- 🚀 Faster compilation (smaller files)
- 🧩 Easier to test individual pieces
- ♻️ More reusable components
- 📖 Easier to understand
- 🎨 Consistent styling
- 🔧 Easier maintenance

## 🦄 LET'S DECOMPOSE & CLEAN! 💫
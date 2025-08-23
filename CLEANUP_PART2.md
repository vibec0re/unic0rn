# 🧹 CLEANUP PART 2 - PROJECT ORGANIZATION OVERHAUL 💫

## 🎯 MISSION: Archive, Organize, and Streamline!

### Phase 1: 📁 Archive Old Planning Docs
**Goal**: Move all planning/status docs to `./docs/archive/`

#### Files to Archive:
- [ ] `ACTUAL_FIXES_DONE.md` → `docs/archive/`
- [ ] `CAREFUL_FIXES.md` → `docs/archive/`
- [ ] `CLEANUP_PLAN.md` → `docs/archive/` (after Phase 2 complete)
- [ ] `FUNCTIONWEB2_PLAN.md` → `docs/archive/`
- [ ] `HONEST_STATUS.md` → `docs/archive/`
- [ ] `IMPLEMENTATION_COMPLETE.md` → `docs/archive/`
- [ ] `INT10H_PLAN.md` → `docs/archive/`
- [ ] `MISSING_COMPONENTS.md` → `docs/archive/`
- [ ] `PYBASE_FEATURE.md` → `docs/archive/`
- [ ] `REST_OF_THE_OWL_COMPLETE.md` → `docs/archive/`
- [ ] `RGROUP_PLAN.md` → `docs/archive/`
- [ ] `RUNGROUP_FEATURES_COMPLETED.md` → `docs/archive/`
- [ ] `SANDBOX.md` → `docs/archive/`

#### Keep in Root:
- `README.md` (main project doc)
- `CLAUDE.md` (active commands reference)
- `INT10H.md` (active protocol reference)

---

### Phase 2: 🐍 Organize Python Demos
**Goal**: Move all Python demos to `./examples/python/`

#### INT10H Graphics Demos → `./examples/python/int10h/`:
- [ ] `int10h_320x240_demo.py`
- [ ] `int10h_debug.py`
- [ ] `int10h_demo.py`
- [ ] `int10h_green.py`
- [ ] `int10h_simple.py`
- [ ] `int10h_test.py`
- [ ] `int10h_unicorn_demo.py`
- [ ] `python_int10h.py`

#### Test Scripts → `./examples/python/tests/`:
- [ ] `debug_json_import.py`
- [ ] `test_encoding_debug.py`
- [ ] `test_import_debug.py`
- [ ] `test_mount_debug.py`
- [ ] `test_python_imports.py`
- [ ] `test_terminal_isolation.py`
- [ ] `test_utf8.py`
- [ ] `test_utf8_simple.py`
- [ ] `test_wasi_fs.py`

#### Interactive → `./examples/python/interactive/`:
- [ ] `python_repl.py`
- [ ] `python_shell.py`

---

### Phase 3: 🖼️ Clean Up Screenshots & Logs
**Goal**: Archive or remove old screenshots and logs

#### Screenshots → `./docs/screenshots/`:
- [ ] `Screenshot from 2025-08-20 22-09-09.png`
- [ ] `Screenshot from 2025-08-21 22-16-26.png`
- [ ] `Screenshot from 2025-08-21 22-22-22.png`
- [ ] `Screenshot from 2025-08-22 18-17-51.png`

#### Logs:
- [ ] `BUG.log` → Analyze and remove or archive

---

### Phase 4: 🕸️ Archive Old Web Version
**Goal**: Move `unic0rn_web` (v1) to archive

- [ ] Move `unic0rn_web/` → `archive/unic0rn_web_v1/`
- [ ] Update any references in Cargo.toml
- [ ] Document migration path in README

---

### Phase 5: 📚 Create Proper Documentation Structure
**Goal**: Establish clean docs hierarchy

```
docs/
├── archive/           # Old planning docs
│   ├── planning/      # Historical plans
│   └── status/        # Old status reports
├── screenshots/       # UI screenshots
├── api/              # API documentation
├── protocols/        # INT10H and other protocols
└── guides/           # User guides
```

---

### Phase 6: 🎯 Final Cleanup Tasks
- [ ] Update main README.md with new structure
- [ ] Create CHANGELOG.md for version history
- [ ] Add .gitignore entries for common temp files
- [ ] Remove any duplicate files
- [ ] Verify all imports/references still work

---

## 🚀 Execution Order:
1. **Create directory structure** first
2. **Archive planning docs** (non-destructive)
3. **Organize Python demos** with README in each category
4. **Archive screenshots** (keep recent ones)
5. **Archive old web version** (after confirming v2 complete)
6. **Update documentation** and references
7. **Final sweep** for stragglers

## 📊 Success Metrics:
- ✅ Root directory has <10 files (only essentials)
- ✅ All demos runnable from `./examples/`
- ✅ Clear separation between active and archived docs
- ✅ No broken imports or references
- ✅ Easy to navigate structure for new contributors

## 🎉 End Goal:
```
/c0de/project/
├── Cargo.toml
├── README.md
├── CLAUDE.md
├── INT10H.md
├── CLEANUP_PART2.md (until complete)
├── examples/
│   ├── python/
│   ├── wasm/
│   └── README.md
├── docs/
│   ├── archive/
│   ├── screenshots/
│   └── protocols/
└── [src directories...]
```

---

**LET'S FUCKING GOOOOOO!!! 🚀💫🦄**
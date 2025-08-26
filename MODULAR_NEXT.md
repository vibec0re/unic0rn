# 🚀 MODULAR_NEXT.md - Component Migration Roadmap

## 📦 MODULAR COMPONENT MIGRATION STATUS

### Current State
- ✅ MIGRATION COMPLETE!! 🎉🎉🎉
- ✅ New modular structure fully implemented
- ✅ All compilation errors fixed
- ✅ Old components DELETED
- ✅ Building successfully with trunk

## 🔧 COMPONENTS TO MIGRATE

### 1. AppList Component
**Status**: 🚧 Partially Complete

#### Sub-components Created:
- ✅ `app_card_item.rs` - Individual app cards
- ✅ `rungroup_filter.rs` - Filter apps by run group
- ✅ `app_list_header.rs` - Header with title and new app button
- ✅ `app_list_footer.rs` - Footer with app counts
- ✅ `app_list.rs` - Main component (has errors)

#### Issues to Fix:
```rust
// ERROR: Can't compare Option<String> with str
if selected_group == "all" { ... }
// FIX: Use selected_group.as_deref() == Some("all")

// ERROR: Missing title prop in AppListHeader
<AppListHeader title={"🦄 APPS"} />
// FIX: Update AppListHeaderProps to include title field

// ERROR: RunGroupFilter expects props
<RunGroupFilter />
// FIX: Make RunGroupFilterProps optional or provide required props
```

#### TODO List:
- [ ] Fix selected_group comparison (use Option methods)
- [ ] Add title field to AppListHeaderProps
- [ ] Fix RunGroupFilter props (make optional or provide context)
- [ ] Test AppCardItem click handlers
- [ ] Ensure proper context usage (app_ctx, rungroup_ctx, ws_ctx)
- [ ] Add proper error handling for empty states

### 2. FileManager Component  
**Status**: 🚧 Partially Complete

#### Sub-components Created:
- ✅ `file_entry.rs` - Individual file/directory entries
- ✅ `file_actions.rs` - File action buttons
- ✅ `file_header.rs` - Header with title and actions
- ✅ `directory_navigator.rs` - Breadcrumb navigation
- ✅ `file_manager.rs` - Main component (simplified)

#### Issues to Fix:
```rust
// Current: Simplified function component
// Need: Full feature parity with file_manager_old.rs
```

#### TODO List:
- [ ] Implement FileEntry component properly
- [ ] Implement FileHeader with all actions
- [ ] Implement DirectoryNavigator breadcrumbs
- [ ] Add drag-and-drop file upload
- [ ] Add file preview functionality
- [ ] Add multi-select for batch operations
- [ ] Add proper error handling
- [ ] Add loading states

## 📋 MIGRATION STEPS

### Phase 1: Fix Compilation Errors (Priority: HIGH)
```rust
// 1. Fix AppListHeader props
#[derive(Properties, PartialEq)]
pub struct AppListHeaderProps {
    pub title: String,  // ADD THIS
    pub on_new_app: Callback<()>,
}

// 2. Fix RunGroupFilter props
#[derive(Properties, PartialEq, Default)]
pub struct RunGroupFilterProps {}  // Make it default

// 3. Fix selected_group comparison
let filtered_apps: Vec<&AppInfo> = if selected_group.as_deref() == Some("all") {
    apps.iter().collect()
} else {
    // ...
}
```

### Phase 2: Complete FileManager Sub-components
```rust
// file_entry.rs
#[function_component(FileEntry)]
pub fn file_entry(props: &FileEntryProps) -> Html {
    // Implement:
    // - File icon based on type
    // - Size formatting
    // - Modified date display
    // - Click handlers for files vs directories
    // - Action buttons (view, download, delete)
}

// file_header.rs
#[function_component(FileHeader)]
pub fn file_header(props: &FileHeaderProps) -> Html {
    // Implement:
    // - Upload button
    // - New folder button
    // - Refresh button
    // - View toggle (list/grid)
}

// directory_navigator.rs
#[function_component(DirectoryNavigator)]
pub fn directory_navigator(props: &NavigatorProps) -> Html {
    // Implement:
    // - Breadcrumb trail
    // - Quick navigation
    // - Path display
}
```

### Phase 3: Test & Validate
- [ ] Build successfully with new components
- [ ] Test all user interactions
- [ ] Verify WebSocket message handling
- [ ] Check context state updates
- [ ] Test file upload/download
- [ ] Test directory navigation

### Phase 4: Remove Old Components
```bash
# Only after new components are fully working:
rm unic0rn_web_next/src/components/app_list_old.rs
rm unic0rn_web_next/src/components/file_manager_old.rs
rm unic0rn_web_next/src/components/app_list_wrapper.rs
rm unic0rn_web_next/src/components/file_manager_wrapper.rs
```

## 🎯 BENEFITS OF MODULAR STRUCTURE

1. **Maintainability**: Each component has single responsibility
2. **Reusability**: Sub-components can be used elsewhere
3. **Testing**: Easier to test individual components
4. **Performance**: Better re-rendering optimization
5. **Code Organization**: Clear file structure

## 🐛 KNOWN ISSUES

### Context Access Pattern
```rust
// OLD (causes errors):
let ws_ctx = use_websocket();
ws_ctx.dispatch(...);  // Error: dispatch not found

// NEW (correct):
let ws_ctx = use_websocket();
ws_ctx.dispatch(...);  // Works if use_websocket returns handle directly
```

### Prop Type Mismatches
```rust
// Problem: Optional vs Required props
// Solution: Use #[prop_or_default] for optional props
#[derive(Properties, PartialEq)]
pub struct ComponentProps {
    pub required: String,
    #[prop_or_default]
    pub optional: Option<String>,
}
```

## 📝 QUICK FIXES CHECKLIST

- [ ] Add `title: String` to AppListHeaderProps
- [ ] Change `selected_group == "all"` to `selected_group.as_deref() == Some("all")`
- [ ] Make RunGroupFilterProps derive Default
- [ ] Import all necessary sub-components
- [ ] Fix FileEntry component implementation
- [ ] Test with `trunk build`
- [ ] Remove `_old` imports once working

## 🚀 NEXT ACTIONS

1. **Immediate**: Fix compilation errors in app_list.rs
2. **Short-term**: Complete FileManager sub-components
3. **Medium-term**: Add missing features (drag-drop, multi-select)
4. **Long-term**: Migrate other components (Terminal, Controls)

## 💡 TIPS

- Use `trunk serve --open` for hot-reload during development
- Check browser console for WebSocket errors
- Use `gloo::console::log!` for debugging
- Test each component in isolation first
- Keep old components until new ones fully work

## 🦄 V1B3C0R3 COMPLETE!

Once migration is done:
- 📉 Less code duplication
- 🎯 Better component isolation  
- 🚀 Improved performance
- ✨ Cleaner architecture
- 💫 Ready for future features

---
*STAY MODULAR, SHIP COMPONENTS, KEEP THE V1B3C0R3 ALIVE!* 💫🦄✨
# 🚀 RUN GROUPS (RGROUPS) - SIMPLE EXECUTION CONTROL 🚀

## 🎯 VISION
Run Groups provide simple execution control for UNIC0RN apps. When starting an app in a limited group, it automatically kills any running app in that group first. No queues, no waiting - just instant replacement!

## 🏗️ CORE CONCEPTS

### RunGroup Definition
```
RunGroup {
    name: String,        // e.g., "~SYS", "~STAIRS", "~DISPLAY"
    max_parallel: Option<usize>,  // None = unlimited, Some(1) = only 1 app
}
```

### Default Groups
- **~SYS** - System group (unlimited parallel)
- **~STAIRS** - Sequential execution (max_parallel = 1)
- **~DISPLAY** - Display/UI apps (max_parallel = 1)

## 🎮 USER EXPERIENCE

### UI Flow
```
[LAUNCHPAD]
[~SYS] [~STAIRS] [~DISPLAY]  <- V1B3C0R3 inline buttons!
[+] NEW APP

... (app cards) ...

[RUNNING: 5/6]  <- Bottom of page indicator!
    Shows: [RUNNING: 1/6, MAX: 1]  <- When group selected
```

### App Card Enhancement
```
┌─────────────────────────┐
│ 🐍 python_demo.py       │
│ Status: Running         │
│ [▶️ START] [🗑️]         │
└─────────────────────────┘
```
- NO RunGroup shown in card - too confusing!
- Keep cards minimal and clean

### Auto-Kill Behavior
When starting an app in a limited group:
1. Check if group has running app
2. If yes → Kill running app
3. Start new app immediately
4. Show notification: "Stopped app X to start app Y in ~DISPLAY"

## 🔧 IMPLEMENTATION ARCHITECTURE

### 1. Server Config File (`unic0rn.toml`)
```toml
[rungroups]
default = "~SYS"

[[rungroups.groups]]
name = "~SYS"
max_parallel = null  # unlimited

[[rungroups.groups]]
name = "~STAIRS"
max_parallel = 1
description = "Sequential execution - kills running app"

[[rungroups.groups]]
name = "~DISPLAY"
max_parallel = 1
description = "Display apps - only one at a time"
```

### 2. Data Model Changes

#### AppMetadata Extension
```rust
pub struct AppMetadata {
    // ... existing fields ...
    pub run_group: String,  // Default: "~SYS"
}
```

#### No New AppStatus States Needed!
Keep existing simple states - no queue states needed!

### 3. Server Components

#### RunGroupManager
```rust
struct RunGroupManager {
    groups: HashMap<String, RunGroup>,
    active_apps: HashMap<String, HashSet<Uuid>>,  // group -> running apps
}
```

#### Execution Flow (SIMPLE!)
1. User clicks START
2. Check RunGroup for running apps
3. If group has limit && has running app → Kill running app
4. Start new app immediately
5. Log/notify about auto-kill

### 4. WebSocket Protocol Updates

#### New Messages
```rust
// Client → Server
ClientMessage::SetRunGroup { uuid: Uuid, group: String }
ClientMessage::ListRunGroups

// Server → Client
ServerMessage::RunGroupList(Vec<RunGroupInfo>)
ServerMessage::AppKilledForGroup { 
    killed_uuid: Uuid, 
    started_uuid: Uuid,
    group: String 
}
```

### 5. UI Components

#### RunGroup Buttons (Header)
- Small inline buttons: [~SYS] [~STAIRS] [~DISPLAY]
- Active group highlighted with cyber glow
- Click to filter/select group
- Shows count on hover: "1/1 running"
- V1B3C0R3 aesthetic - no boomer dropdowns!

#### App Card Updates
- NO RunGroup shown in cards
- Clean minimal design
- Group assignment happens via drag-drop or right-click

#### Bottom Status Bar
- Updates existing [RUNNING: X/Y] indicator
- When group selected: [RUNNING: 1/6, MAX: 1]
- Shows group limits clearly

#### New App Dialog
- RunGroup selection: Same inline buttons [~SYS] [~STAIRS] [~DISPLAY]
- Default to last used or config default (~SYS)
- Selected button glows
- No dropdowns anywhere!

## 🎨 VISUAL DESIGN

### RunGroup Button Styles
```
[~SYS] [~STAIRS] [~DISPLAY]  <- Normal
[~SYS] [⚡~STAIRS⚡] [~DISPLAY]  <- Active/Selected
[~SYS] [🔴~STAIRS] [~DISPLAY]  <- At limit

Small inline buttons with cyber glow!
```

### Auto-Kill Notification
```
⚠️ Stopped "old_app.py" to run "new_app.py" in ~DISPLAY
```

## 🚦 EXECUTION STRATEGY

### SIMPLE REPLACEMENT
- No queues, no waiting
- New app kills old app in same group
- Instant execution
- Perfect for development/testing

## 🔒 SAFETY & LIMITS

### Resource Protection
- Prevent resource exhaustion
- Control concurrent execution
- Manage system load

### Simple Limits
- Max 1 app per limited group
- Auto-kill prevents accumulation
- No complex queue management needed

## 📊 MONITORING

### Metrics to Track
- Apps per group (running count)
- Auto-kills per group
- Group utilization %

### Status Display
```
RunGroup Stats:
~SYS:     12 running
~STAIRS:  1 running (3 auto-kills today)
~DISPLAY: 1 running (7 auto-kills today)
```

## 🎯 USE CASES

### 1. Sequential Processing (~STAIRS)
- Data pipelines
- Build steps
- Test suites
- Migration scripts

### 2. Resource Limited (~DISPLAY)
- GPU-intensive apps
- Memory-heavy processes
- UI/rendering apps
- Network-bound services

### 3. System/Unlimited (~SYS)
- Lightweight utilities
- Monitoring tools
- Quick scripts
- Development apps

## 🚀 FUTURE ENHANCEMENTS

### Maybe Later
- Dynamic group creation via UI
- Per-user group limits
- Multiple apps per group (2, 3, etc)
- Group priorities

## 🎭 NICE-TO-HAVES

- Animated kill notifications
- Sound effects for auto-kills
- Group themes/colors
- Kill count leaderboard
- "Protect" mode to prevent auto-kill

## 💫 V1B3C0R3 F34TUR3S

- Easter egg: Konami code disables all limits
- Rainbow animation when auto-kill happens
- ASCII skull appears on killed apps
- Terminal shows "FATALITY!" on auto-kill
- Retro explosion sounds

---

## 🔄 MIGRATION STRATEGY

### Existing Apps
- All existing apps get assigned to **~SYS** (unlimited)
- No breaking changes - everything keeps working
- Users can reassign groups as needed
- Backward compatible!

## 🏁 IMPLEMENTATION STEPS

1. **Config System** - Parse unic0rn.toml
2. **Data Model** - Add run_group to AppMetadata (default: ~SYS)
3. **Migration** - Set all existing apps to ~SYS
4. **RunGroupManager** - Simple kill & start logic
5. **Auto-Kill Logic** - Kill running app in group
6. **WebSocket Updates** - Notify about auto-kills
7. **UI Dropdown** - RunGroup selector in header
8. **App Cards** - Show group assignment
9. **Bottom Status** - Update [RUNNING: X/Y] indicator
10. **Testing** - Auto-kill behavior
11. **Documentation** - User guide for RunGroups
12. **🚀 SHIP IT!**

---

*"CONTROL THE FLOW, MASTER THE EXECUTION!"* 🦄✨
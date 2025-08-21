# 🚀 RUN GROUPS (RGROUPS) - EXECUTION CONTROL SYSTEM 🚀

## 🎯 VISION
Run Groups provide execution control and resource management for UNIC0RN apps. Each app can be assigned to a RunGroup that controls parallel execution limits and scheduling behavior.

## 🏗️ CORE CONCEPTS

### RunGroup Definition
```
RunGroup {
    name: String,        // e.g., "~SYS", "~STAIRS", "~DISPLAY"
    max_parallel: Option<usize>,  // None = unlimited, Some(n) = max n apps running
    priority: u8,        // 0-255, higher = more priority
    queue_strategy: QueueStrategy,  // FIFO, LIFO, Priority
}
```

### Default Groups
- **~SYS** - System group (unlimited parallel, high priority)
- **~STAIRS** - Sequential execution (max_parallel = 1)
- **~DISPLAY** - Display/UI apps (configurable limit)

## 🎮 USER EXPERIENCE

### UI Flow
```
[LAUNCHPAD]
├── [RunGroups ▼]  <- NEW DROPDOWN!
│   ├── ~SYS (∞)
│   ├── ~STAIRS (1/1) 🔴
│   └── ~DISPLAY (2/3) 🟡
└── [+] NEW APP
```

### App Card Enhancement
```
┌─────────────────────────┐
│ 🐍 python_demo.py       │
│ RunGroup: ~STAIRS       │
│ Status: QUEUED (2nd)    │
│ [▶️ START] [🗑️]         │
└─────────────────────────┘
```

## 🔧 IMPLEMENTATION ARCHITECTURE

### 1. Server Config File (`unic0rn_config.toml`)
```toml
[rungroups]
default = "~SYS"

[[rungroups.groups]]
name = "~SYS"
max_parallel = null  # unlimited
priority = 200
queue_strategy = "FIFO"

[[rungroups.groups]]
name = "~STAIRS"
max_parallel = 1
priority = 100
queue_strategy = "FIFO"
description = "Sequential execution - one at a time"

[[rungroups.groups]]
name = "~DISPLAY"
max_parallel = 3
priority = 150
queue_strategy = "Priority"
description = "Display/UI apps - max 3 concurrent"
```

### 2. Data Model Changes

#### AppMetadata Extension
```rust
pub struct AppMetadata {
    // ... existing fields ...
    pub run_group: String,  // Default: "~SYS"
}
```

#### New AppStatus States
```rust
pub enum AppStatus {
    Stopped,
    Running { pid: u32, started_at: DateTime<Utc> },
    Queued { position: usize, run_group: String },  // NEW!
    Starting,  // NEW!
}
```

### 3. Server Components

#### RunGroupManager
```rust
struct RunGroupManager {
    groups: HashMap<String, RunGroup>,
    active_apps: HashMap<String, HashSet<Uuid>>,  // group -> running apps
    queued_apps: HashMap<String, VecDeque<Uuid>>, // group -> queue
}
```

#### Execution Flow
1. User clicks START
2. Check RunGroup limits
3. If under limit → Start immediately
4. If at limit → Add to queue, status = QUEUED
5. When app stops → Check queue, start next

### 4. WebSocket Protocol Updates

#### New Messages
```rust
// Client → Server
ClientMessage::SetRunGroup { uuid: Uuid, group: String }
ClientMessage::ListRunGroups

// Server → Client
ServerMessage::RunGroupList(Vec<RunGroupInfo>)
ServerMessage::AppQueued { uuid: Uuid, position: usize }
ServerMessage::QueueUpdate { group: String, queue: Vec<QueuedApp> }
```

### 5. UI Components

#### RunGroup Dropdown (Header)
- Shows all available groups
- Live counter: "~STAIRS (1/1)" 
- Color coding:
  - 🟢 Green: Has capacity
  - 🟡 Yellow: Near limit
  - 🔴 Red: At limit (queue active)

#### App Card Updates
- Show assigned RunGroup
- If QUEUED: Show position in queue
- Allow changing RunGroup (stops app if running)

#### New App Dialog
- RunGroup selector dropdown
- Default to last used or config default
- Show group description on hover

## 🎨 VISUAL DESIGN

### RunGroup Status Badge
```
~STAIRS [█░░░░] 1/1 (3 queued)
~DISPLAY [███░░] 3/5
~SYS [∞] unlimited
```

### Queue Visualization
```
~STAIRS Queue:
1. 🐍 data_processor.py [RUNNING]
2. 🦀 analyzer.wasm [QUEUED]
3. 🐍 report_gen.py [QUEUED]
```

## 🚦 EXECUTION STRATEGIES

### FIFO (First In First Out)
- Default strategy
- Fair scheduling
- Apps run in order submitted

### LIFO (Last In First Out)
- Stack-based execution
- Latest request runs first
- Good for interactive workflows

### Priority
- Apps have priority scores
- Higher priority runs first
- Can be set per-app or inherited from user

## 🔒 SAFETY & LIMITS

### Resource Protection
- Prevent resource exhaustion
- Control concurrent execution
- Manage system load

### Queue Limits
- Max queue size per group (default: 100)
- Timeout for queued apps (default: 1 hour)
- Dead letter queue for expired items

## 📊 MONITORING

### Metrics to Track
- Apps per group (running/queued)
- Average queue time
- Group utilization %
- Queue overflow events

### Status Display
```
RunGroup Stats:
~SYS:     12 running, 0 queued
~STAIRS:  1 running, 5 queued (avg wait: 2m30s)
~DISPLAY: 3 running, 0 queued (60% capacity)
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

### Phase 2
- Dynamic group creation via UI
- Per-user group limits
- Group dependencies (GroupA must finish before GroupB)
- Resource quotas (CPU/Memory per group)

### Phase 3
- Distributed execution across multiple servers
- Group migration between servers
- Automatic scaling based on queue depth
- ML-based queue time prediction

## 🎭 NICE-TO-HAVES

- Animated queue position updates
- Sound effects when moving in queue
- Group themes/colors
- Slack/Discord notifications for queue events
- "Express lane" for premium users
- Group templates for common patterns

## 💫 V1B3C0R3 F34TUR3S

- Easter egg: Konami code unlocks unlimited groups
- Rainbow animation when all groups at capacity
- ASCII art visualization of queue status
- Terminal-based queue manager CLI
- Retro beep sounds for queue movement

---

## 🏁 IMPLEMENTATION STEPS

1. **Config System** - Parse unic0rn_config.toml
2. **Data Model** - Add run_group to AppMetadata
3. **RunGroupManager** - Core execution control
4. **Queue System** - Implement queueing logic
5. **WebSocket Updates** - Protocol for queue events
6. **UI Dropdown** - RunGroup selector in header
7. **App Cards** - Show group & queue status
8. **Testing** - Queue edge cases & limits
9. **Documentation** - User guide for RunGroups
10. **🚀 SHIP IT!**

---

*"CONTROL THE FLOW, MASTER THE EXECUTION!"* 🦄✨
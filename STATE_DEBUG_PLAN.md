# 🔍 STATE_DEBUG_PLAN: Process Manager State Synchronization Issue

## 🐛 Problem Summary
When an app with AUTO-RESTART completes naturally:
- Server shows: `🚀 Starting app...`  
- But then: `Server error: App already running` 
- App appears not running but process_manager thinks it is

## 🔎 Root Cause Analysis

### Current Flow (BROKEN)
1. **App Starts**: 
   - ✅ Registered in `process_manager` (pid assigned)
   - ✅ Registered in `rungroups`
   - ✅ Status updated in `repository`

2. **App Completes Naturally**:
   - ✅ `completion_tx.send(uuid)` triggered
   - ✅ WebSocket session unregisters from `rungroups`
   - ✅ Repository status updated to `Stopped`
   - ❌ **MISSING**: Process NOT removed from `process_manager`!

3. **Auto-Restart Attempts**:
   - ✅ `restart_manager` calls `runner.stop_app()` (line 233)
   - ❌ But app already completed - no entry to remove
   - ✅ Then calls `runner.start_app()`
   - ❌ **FAILS**: `process_manager.is_running()` returns true!

## 📍 Critical Code Locations

### 1. **The Check** (`/c0de/project/unic0rn_server/src/runner/mod.rs:33-36`)
```rust
// Check if already running
if self.process_manager.is_running(&uuid).await {
    return Err(unic0rn_data::AppError::AlreadyRunning(uuid));
}
```

### 2. **Missing Cleanup** (`/c0de/project/unic0rn_server/src/runner/sandbox/wasi_runtime.rs:109-112`)
```rust
// Notify completion
if let Some(tx) = completion_tx {
    let _ = tx.send(uuid).await;
}
// ⚠️ Task handle still registered in process_manager!
```

### 3. **Completion Handler** (`/c0de/project/unic0rn_server/src/websocket/session.rs:81-106`)
```rust
while let Some(uuid) = completion_rx.recv().await {
    // Unregister from RunGroups when app completes
    state.rungroups.unregister(uuid).await;
    // ⚠️ Should also clean process_manager here!
}
```

## 🛠️ Solution Options

### Option A: Clean on Natural Completion (RECOMMENDED)
**Location**: In sandbox executors after sending completion
```rust
// After: let _ = tx.send(uuid).await;
// Add: Clean up process manager entry
process_manager.cleanup_completed(uuid).await;
```

### Option B: Clean in Completion Handler
**Location**: WebSocket session completion handler
```rust
// After: state.rungroups.unregister(uuid).await;
// Add: Clean up process state
state.runner.cleanup_completed_app(uuid).await;
```

### Option C: Check-and-Clean on Start
**Location**: Before `is_running()` check
```rust
// Check if handle is actually alive
if self.process_manager.is_zombie(&uuid).await {
    self.process_manager.cleanup_zombie(&uuid).await;
}
```

## 🔧 Implementation Steps

1. **Add cleanup method to ProcessManager**:
```rust
pub async fn cleanup_completed(&self, uuid: &Uuid) {
    let mut apps = self.running_apps.write().await;
    if let Some(app) = apps.remove(uuid) {
        info!("🧹 Cleaned up completed app {} (PID {})", uuid, app.pid);
    }
}
```

2. **Call cleanup after natural completion**:
   - In `wasi_native.rs` after completion
   - In `wasi_runtime.rs` after completion
   - OR in WebSocket completion handler

3. **Test scenarios**:
   - ✅ Normal completion → cleanup → restart works
   - ✅ User stop → cleanup → can restart  
   - ✅ Crash → cleanup → auto-restart works
   - ✅ Multiple rapid restarts work

## 🎯 Quick Fix (Immediate)
Add to `/c0de/project/unic0rn_server/src/websocket/session.rs:83`:
```rust
// Clean up process manager state when app completes
let _ = state.runner.cleanup_completed_app(uuid).await;
```

## 📊 State Tracking Diagram
```
Start App:
  ProcessManager: ✅ Register (PID 1000)
  RunGroups:      ✅ Register  
  Repository:     ✅ Status=Running

App Completes:
  ProcessManager: ❌ Still has PID 1000 (LEAK!)
  RunGroups:      ✅ Unregistered
  Repository:     ✅ Status=Stopped

Restart Attempt:
  ProcessManager: ❌ is_running() = true (WRONG!)
  Result:         💥 AlreadyRunning Error
```

## 🔍 Debug Commands
```bash
# Watch for the error pattern
grep -A5 -B5 "App already running" server.log

# Track process manager state changes  
grep "Registered app\|Cleaned up" server.log

# Monitor restart attempts
grep "Restarting app\|Auto-restart" server.log
```

## ⚡ Priority: HIGH
This breaks the entire auto-restart feature. Apps can only restart once because the process_manager state is never cleaned up after natural completion.
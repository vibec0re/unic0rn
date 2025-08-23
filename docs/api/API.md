# 📚 UNIC0RN API Documentation

## WebSocket API

### Connection

**Endpoint**: `ws://localhost:3030/ws`  
**Protocol**: Binary (bincode serialization)  
**Heartbeat**: 30s interval  

### Authentication
No authentication required for local development. Production deployments should implement token-based auth.

## 📨 Client Messages

### `ListApps`
Request list of all uploaded applications.

**Request**:
```rust
ClientMessage::ListApps
```

**Response**:
```rust
ServerMessage::AppList(Vec<AppInfo>)
```

**Example**:
```javascript
// JavaScript client
const msg = { type: "ListApps" };
ws.send(encode(msg));
```

---

### `StartApp`
Start execution of an uploaded application.

**Request**:
```rust
ClientMessage::StartApp { uuid: Uuid }
```

**Parameters**:
- `uuid`: Unique identifier of the app to start

**Response**:
```rust
ServerMessage::AppStarted { uuid: Uuid }
// Followed by:
ServerMessage::AppOutput { uuid: Uuid, data: Vec<u8> }
```

**Error Response**:
```rust
ServerMessage::Error { message: String }
```

---

### `StopApp`
Terminate a running application.

**Request**:
```rust
ClientMessage::StopApp { uuid: Uuid }
```

**Response**:
```rust
ServerMessage::AppStopped { uuid: Uuid, reason: String }
```

---

### `DeleteApp`
Remove an application from the repository.

**Request**:
```rust
ClientMessage::DeleteApp { uuid: Uuid }
```

**Response**:
```rust
ServerMessage::AppDeleted { uuid: Uuid }
```

---

### `UploadFile`
Upload a WASM component or Python script.

**Request**:
```rust
ClientMessage::UploadFile { 
    name: String, 
    data: Vec<u8> 
}
```

**Parameters**:
- `name`: Filename (must end in `.wasm` or `.py`)
- `data`: Raw file bytes

**Response**:
```rust
ServerMessage::FileUploaded { 
    uuid: Uuid, 
    name: String 
}
// Followed by:
ServerMessage::AppList(Vec<AppInfo>)
```

**Size Limits**:
- Max file size: 100MB
- Python scripts: 10MB recommended

---

### `TTYInput`
Send keyboard input to a running application.

**Request**:
```rust
ClientMessage::TTYInput { 
    uuid: Uuid, 
    data: Vec<u8> 
}
```

**Parameters**:
- `uuid`: Target app UUID
- `data`: UTF-8 encoded input bytes

**Note**: Input is buffered and delivered to app's stdin.

---

### `ListFiles`
List files in a directory.

**Request**:
```rust
ClientMessage::ListFiles { path: String }
```

**Response**:
```rust
ServerMessage::FileList { 
    path: String, 
    files: Vec<FileInfo> 
}
```

---

### `CreateDirectory`
Create a new directory.

**Request**:
```rust
ClientMessage::CreateDirectory { path: String }
```

**Response**:
```rust
ServerMessage::DirectoryCreated { path: String }
```

---

### `DeleteFile`
Delete a file or directory.

**Request**:
```rust
ClientMessage::DeleteFile { path: String }
```

**Response**:
```rust
ServerMessage::FileDeleted { path: String }
```

---

### `GetFileContent`
Retrieve file contents.

**Request**:
```rust
ClientMessage::GetFileContent { path: String }
```

**Response**:
```rust
ServerMessage::FileContent { 
    path: String, 
    content: Vec<u8> 
}
```

## 📬 Server Messages

### `AppList`
Complete list of available applications.

```rust
ServerMessage::AppList(Vec<AppInfo>)

struct AppInfo {
    metadata: AppMetadata,
    app_type: AppType,
    created_at: DateTime<Utc>,
    size_bytes: u64,
}

struct AppMetadata {
    uuid: Uuid,
    about: WasmMetadata,
}

struct WasmMetadata {
    name: String,
    version: String,
    author: String,
    description: String,
}

enum AppType {
    Module,
    Component,
    PythonScript,
}
```

---

### `AppStarted`
Confirmation that app has started.

```rust
ServerMessage::AppStarted { uuid: Uuid }
```

---

### `AppStopped`
Notification that app has terminated.

```rust
ServerMessage::AppStopped { 
    uuid: Uuid, 
    reason: String 
}
```

**Reason values**:
- `"Completed successfully"`
- `"User requested stop"`
- `"Runtime error: <details>"`
- `"Timeout exceeded"`
- `"Out of memory"`

---

### `AppOutput`
Streaming output from running application.

```rust
ServerMessage::AppOutput { 
    uuid: Uuid, 
    data: Vec<u8> 
}
```

**Notes**:
- Data contains raw stdout/stderr bytes
- May include ANSI escape sequences
- May include INT10H graphics commands
- UTF-8 encoding expected but not guaranteed

---

### `AppMetrics`
Resource usage statistics.

```rust
ServerMessage::AppMetrics { 
    uuid: Uuid, 
    metrics: ResourceStats 
}

struct ResourceStats {
    cpu_usage_percent: f32,
    memory_bytes: u64,
    runtime_seconds: u64,
    output_bytes_total: u64,
}
```

**Update Frequency**: Every 1 second while app is running

---

### `Error`
Error notification.

```rust
ServerMessage::Error { message: String }
```

## 🎮 INT10H Graphics Protocol

Special escape sequences for graphics rendering.

### Format
```
ESC[10;<cmd>;<params>h
```

### Commands Reference

#### Clear Screen (0)
```
\x1b[10;0h
```

#### Draw Rectangle (1)
```
\x1b[10;1;<x>;<y>;<width>;<height>;<color>h
```
- `color`: Hex color string (e.g., "#FF00FF")

#### Draw Sprite (2)
```
\x1b[10;2;<x>;<y>;<width>;<height>;<base64_data>h
```
- `base64_data`: Base64-encoded RGBA pixel data

#### Draw Text (3)
```
\x1b[10;3;<x>;<y>;<color>;<text>h
```
- `text`: UTF-8 text string

#### Draw Line (4)
```
\x1b[10;4;<x1>;<y1>;<x2>;<y2>;<color>h
```

#### Draw Circle (5)
```
\x1b[10;5;<x>;<y>;<radius>;<color>h
```

### Python Example
```python
import sys

# Clear screen
print("\x1b[10;0h", end='', flush=True)

# Draw cyan rectangle
print("\x1b[10;1;50;50;200;100;#00FFFFh", end='', flush=True)

# Draw text
print("\x1b[10;3;60;80;#FFFFFF;Hello World!h", end='', flush=True)
```

### Rust Example
```rust
// Clear screen
print!("\x1b[10;0h");

// Draw rectangle
print!("\x1b[10;1;{};{};{};{};{}h", x, y, w, h, color);

// Force flush
std::io::stdout().flush().unwrap();
```

## 🔌 CLI API

### Commands

#### Upload WASM Component
```bash
unic0rn_cli upload <file.wasm>
```

#### Upload Python Script
```bash
unic0rn_cli upload-python <script.py>
```

#### List Applications
```bash
unic0rn_cli list
```

#### Start Application
```bash
unic0rn_cli start <uuid>
```

#### Stop Application
```bash
unic0rn_cli stop <uuid>
```

#### Delete Application
```bash
unic0rn_cli delete <uuid>
```

#### Run Test Suite
```bash
unic0rn_cli test
```

### Environment Variables

- `UNIC0RN_SERVER`: Server URL (default: `ws://localhost:3030/ws`)
- `UNIC0RN_TIMEOUT`: Command timeout in seconds (default: 30)
- `UNIC0RN_DEBUG`: Enable debug output (0/1)

## 🔐 Error Codes

| Code | Description | Recovery |
|------|-------------|----------|
| 1001 | Invalid message format | Check message encoding |
| 1002 | App not found | Verify UUID exists |
| 1003 | App already running | Stop before restarting |
| 1004 | Upload failed | Check file format/size |
| 1005 | Runtime error | Check app logs |
| 1006 | Permission denied | Check file permissions |
| 1007 | Out of memory | Reduce memory usage |
| 1008 | Timeout exceeded | Increase timeout limit |
| 1009 | Invalid file type | Use .wasm or .py files |
| 1010 | Connection lost | Reconnect WebSocket |

## 📊 Rate Limits

| Operation | Limit | Window |
|-----------|-------|--------|
| Uploads | 10 | 1 minute |
| Start requests | 20 | 1 minute |
| TTY input | 100 | 1 second |
| File operations | 50 | 1 minute |
| WebSocket messages | 1000 | 1 minute |

## 🔄 WebSocket Reconnection

### Client Implementation
```javascript
class ReconnectingWebSocket {
    constructor(url) {
        this.url = url;
        this.reconnectInterval = 1000;
        this.maxReconnectInterval = 30000;
        this.reconnectDecay = 1.5;
        this.reconnectAttempts = 0;
        this.connect();
    }

    connect() {
        this.ws = new WebSocket(this.url);
        
        this.ws.onopen = () => {
            this.reconnectAttempts = 0;
        };
        
        this.ws.onclose = () => {
            this.reconnect();
        };
    }

    reconnect() {
        const timeout = Math.min(
            this.reconnectInterval * Math.pow(
                this.reconnectDecay, 
                this.reconnectAttempts
            ),
            this.maxReconnectInterval
        );
        
        setTimeout(() => {
            this.reconnectAttempts++;
            this.connect();
        }, timeout);
    }
}
```

## 🎯 Best Practices

### Message Handling
1. Always validate message types before processing
2. Handle partial messages and buffering
3. Implement timeout for long-running operations
4. Use exponential backoff for retries

### File Uploads
1. Validate file type before upload
2. Check file size limits
3. Use chunked upload for large files
4. Verify upload completion

### Output Processing
1. Buffer output for efficiency
2. Handle ANSI escape sequences
3. Parse INT10H commands separately
4. Implement max buffer size

### Resource Management
1. Monitor metrics regularly
2. Set resource limits for apps
3. Implement cleanup on disconnect
4. Use connection pooling

---

## 🦄 V1B3C0R3 API Complete! 💫

For SDK documentation, see [SDK.md](SDK.md)  
For examples, see [/examples/](../../examples/)
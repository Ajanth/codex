# Event Hooks

Event hooks allow you to run custom commands when specific events occur during Codex operation. This feature enables integration with notification systems, sound alerts, logging, and custom automation.

## Overview

Codex supports two types of hooks:

1. **Blocking Hooks**: Execute and wait for completion before proceeding
2. **Non-blocking Hooks**: Fire-and-forget execution, don't wait for completion

## Configuration

Add hooks to your `~/.codex/config.toml`:

```toml
[hooks]
# Blocking hook - runs when approval is required
on-approval-required = ["command", "arg1", "arg2"]

# Non-blocking hook - runs when a task completes
on-task-complete = ["command", "arg1", "arg2"]
```

## Available Hooks

### `on-approval-required` (Blocking)

Triggered when Codex needs user approval to execute a command or apply a patch.

**Behavior**: Blocking - Codex waits for the command to complete before showing the approval prompt.

**Use cases**:
- Play an alert sound to grab user attention
- Send a critical notification
- Run a script to prepare the environment for approval

**Payload** (passed as JSON to the command):
```json
{
  "type": "approval-required",
  "thread-id": "conversation-uuid",
  "call-id": "unique-call-identifier",
  "cwd": "/current/working/directory",
  "command": ["ls", "-la"],  // null for patch approvals
  "reason": "Optional reason for the approval request"
}
```

**Example configurations**:
```toml
# Play a sound
[hooks]
on-approval-required = ["play", "/usr/share/sounds/alert.wav"]

# Desktop notification (Linux)
[hooks]
on-approval-required = ["notify-send", "-u", "critical", "Codex Approval Required"]

# macOS notification
[hooks]
on-approval-required = ["osascript", "-e", "display notification \"Approval Required\" with title \"Codex\""]

# Custom script that processes the JSON payload
[hooks]
on-approval-required = ["/path/to/handle-approval.sh"]
```

### `on-task-complete` (Non-blocking)

Triggered when an agent turn completes successfully.

**Behavior**: Non-blocking - Command is spawned and Codex continues immediately.

**Use cases**:
- Desktop notification when task is done
- Play a completion sound
- Log completion events
- Trigger downstream automation

**Payload** (passed as JSON to the command):
```json
{
  "type": "task-complete",
  "thread-id": "conversation-uuid",
  "turn-id": "turn-identifier",
  "cwd": "/current/working/directory",
  "input-messages": ["User's request"],
  "last-assistant-message": "Assistant's final response"
}
```

**Example configurations**:
```toml
# Desktop notification
[hooks]
on-task-complete = ["notify-send", "Codex", "Task Complete"]

# Play a sound
[hooks]
on-task-complete = ["play", "/usr/share/sounds/complete.wav"]

# Log to file
[hooks]
on-task-complete = ["sh", "-c", "echo \"Task complete: $(date)\" >> ~/codex-log.txt"]

# macOS notification with sound
[hooks]
on-task-complete = ["osascript", "-e", "display notification \"Task complete\" with title \"Codex\" sound name \"Glass\""]
```

## Writing Custom Hook Scripts

Your hook commands receive the event payload as a JSON string in the last argument.

### Example: Bash Script

```bash
#!/bin/bash
# save as: ~/.codex/hooks/approval-handler.sh

# The last argument is the JSON payload
PAYLOAD="$@"
echo "$PAYLOAD" | jq '.'

# Extract event type
EVENT_TYPE=$(echo "$PAYLOAD" | jq -r '.type')

if [ "$EVENT_TYPE" = "approval-required" ]; then
    # Play a sound
    play /usr/share/sounds/alert.wav

    # Show notification with the command
    COMMAND=$(echo "$PAYLOAD" | jq -r '.command | join(" ")')
    notify-send "Codex Approval" "Command: $COMMAND"
fi
```

Make it executable:
```bash
chmod +x ~/.codex/hooks/approval-handler.sh
```

Configure in `~/.codex/config.toml`:
```toml
[hooks]
on-approval-required = ["/home/user/.codex/hooks/approval-handler.sh"]
```

### Example: Python Script

```python
#!/usr/bin/env python3
# save as: ~/.codex/hooks/task-complete.py

import sys
import json
from datetime import datetime

# Last argument is the JSON payload
payload = json.loads(sys.argv[-1])

if payload['type'] == 'task-complete':
    # Log to file
    with open('/tmp/codex-tasks.log', 'a') as f:
        f.write(f"{datetime.now()}: Task {payload['turn-id']} completed\\n")
        f.write(f"  Input: {payload['input-messages']}\\n")
        f.write(f"  Response: {payload.get('last-assistant-message', 'None')}\\n\\n")

    # You could also send to a monitoring system, webhook, etc.
```

Make it executable:
```bash
chmod +x ~/.codex/hooks/task-complete.py
```

Configure in `~/.codex/config.toml`:
```toml
[hooks]
on-task-complete = ["/home/user/.codex/hooks/task-complete.py"]
```

## Platform-Specific Examples

### Linux

```toml
[hooks]
# Using notify-send (requires libnotify)
on-approval-required = ["notify-send", "-u", "critical", "-i", "dialog-warning", "Codex", "Approval Required"]
on-task-complete = ["notify-send", "-i", "dialog-information", "Codex", "Task Complete"]

# Using paplay for sound (PulseAudio)
on-approval-required = ["paplay", "/usr/share/sounds/freedesktop/stereo/dialog-warning.oga"]
on-task-complete = ["paplay", "/usr/share/sounds/freedesktop/stereo/complete.oga"]
```

### macOS

```toml
[hooks]
# Using osascript for notifications
on-approval-required = ["osascript", "-e", "display notification \\"Approval required\\" with title \\"Codex\\" sound name \\"Ping\\""]
on-task-complete = ["osascript", "-e", "display notification \\"Task complete\\" with title \\"Codex\\" sound name \\"Glass\\""]

# Using afplay for sound
on-approval-required = ["afplay", "/System/Library/Sounds/Ping.aiff"]
on-task-complete = ["afplay", "/System/Library/Sounds/Glass.aiff"]
```

### Windows

```toml
[hooks]
# Using PowerShell for notifications (Windows 10+)
on-approval-required = ["powershell", "-Command", "New-BurntToastNotification -Text 'Codex', 'Approval Required'"]
on-task-complete = ["powershell", "-Command", "New-BurntToastNotification -Text 'Codex', 'Task Complete'"]

# Playing system sound
on-approval-required = ["powershell", "-c", "[System.Media.SystemSounds]::Exclamation.Play()"]
on-task-complete = ["powershell", "-c", "[System.Media.SystemSounds]::Asterisk.Play()"]
```

## Best Practices

1. **Keep blocking hooks fast**: Since `on-approval-required` blocks execution, keep these commands quick (< 1 second)

2. **Test your hooks**: Run your hook commands manually with sample JSON to verify they work:
   ```bash
   /path/to/hook.sh '{"type":"approval-required","thread-id":"test","call-id":"test","cwd":"/tmp","command":["ls"],"reason":"test"}'
   ```

3. **Error handling**: Hooks that fail won't break Codex, but errors are logged. Check logs if hooks aren't working.

4. **Security**: Be careful with hooks that process the JSON payload - validate and sanitize inputs.

5. **Platform compatibility**: Test hooks on your platform - not all systems have the same commands available.

## Troubleshooting

**Hook not running?**
- Check that the command exists: `which <command>`
- Verify the command is executable: `ls -l /path/to/script`
- Check Codex logs for error messages

**Hook running but not working as expected?**
- Test the command manually with sample JSON
- Add logging to your custom scripts to debug
- Check that required dependencies are installed (e.g., `jq`, notification daemons)

## Comparison with Legacy `notify` Option

The new hooks system extends the legacy `notify` configuration:

**Legacy (still supported)**:
```toml
notify = ["notify-send", "Codex"]
```
- Only fires on task completion
- Non-blocking
- Limited to a single event type

**New hooks system**:
```toml
[hooks]
on-approval-required = ["play", "alert.wav"]  # New!
on-task-complete = ["notify-send", "Codex", "Done"]
```
- Multiple event types
- Blocking and non-blocking modes
- More flexible and extensible

Both can coexist in your configuration, but we recommend migrating to the hooks system for new configurations.

# Per-port crash-log location

Native ports use `RES/LOGS/latest.log` inside each port directory:

- `PORTS/C/RES/LOGS/latest.log`
- `PORTS/CPP/RES/LOGS/latest.log`
- `PORTS/ASM/RES/LOGS/latest.log`
- `PORTS/BASIC/RES/LOGS/latest.log`

The `latest.log` placeholders are empty by design; the user will populate them. Crash hooks are not wired yet. Once the log format/content is supplied, each port's startup, resource loading, runtime failure and unclean-exit paths can be connected to the appropriate log writer.

Embedded ESP32-S3 keeps its persistent log at LittleFS `/CRUSH.log`; the browser edition stores log text in browser storage and exports it because browser code cannot silently write arbitrary local files.

A log record should include timestamp (if available), port/version, stage, error code, concise message and relevant OS/runtime error details. Never log passwords, tokens or unrelated user data. A log file being present does not itself mean crash capture is wired or verified.

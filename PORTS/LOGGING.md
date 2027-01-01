# Per-port crash-log location

Native ports reserve `LOGS/CRUSH.log` inside their own port directory:

- `PORTS/C/LOGS/CRUSH.log`
- `PORTS/CPP/LOGS/CRUSH.log`
- `PORTS/ASM/LOGS/CRUSH.log`
- `PORTS/BASIC/LOGS/CRUSH.log`

The actual log files are intentionally not created in this change. Once they are added, each port's startup, resource loading, runtime failure and unclean-exit paths will be connected to the appropriate log writer.

Embedded ESP32-S3 keeps its persistent log at LittleFS `/CRUSH.log`; the browser edition stores log text in browser storage and exports it because browser code cannot silently write arbitrary local files.

A log record should include timestamp (if available), port/version, stage, error code, concise message and relevant OS/runtime error details. Never log passwords, tokens or unrelated user data. A log file being present does not itself mean crash capture is wired or verified.

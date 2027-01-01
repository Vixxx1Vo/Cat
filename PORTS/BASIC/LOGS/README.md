# BASIC diagnostics directory

The per-port crash log will live here as `CRUSH.log`.

The log file itself is intentionally not created yet. After it is added, wire this port's startup marker, resource-loading errors, runtime failures and unclean-exit detection to append structured records here. Follow the shared contract in [../../LOGGING.md](../../LOGGING.md).

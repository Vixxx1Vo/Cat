# Cat C++17 — Windows

**Port ID:** `CPP_Windows` · **OS:** Windows 10/11 and Windows Server · **Language:** C++17  
**Status:** source present; CI build verification pending.

Standalone Windows console player. Requires CMake 3.16+ and Visual Studio Build Tools/MSVC or another compatible C++17 toolchain.

```powershell
.\RUN\build.ps1
.\RUN\run.ps1
```

Frames are loaded from this port's own `RES/TEXT` files. This is a desktop userspace app, not a kernel/firmware port. No 1 KiB or 24 KiB memory compliance is claimed; runtime, OS and console allocations are separate.

`RES/LOGS/latest.log` is reserved; crash logging is not wired.

# Cat C++17 — Linux

**Port ID:** `CPP_Linux` · **OS:** Linux · **Language:** C++17  
**Status:** source present; CI build verification pending.

Standalone Linux terminal player. Requires CMake 3.16+ and GCC/Clang with C++17.

```sh
sh RUN/build.sh
sh RUN/run.sh
```

Frames are loaded from this port's own `RES/TEXT` files. This is a desktop userspace app, not a kernel/firmware port. No 1 KiB or 24 KiB memory compliance is claimed; runtime, OS and terminal allocations are separate.

`RES/LOGS/latest.log` is reserved; crash logging is not wired.

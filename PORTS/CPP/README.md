# Cat in C++

**Status:** planned generic C++ port. The ESP implementation is maintained separately in ../ESP/CPP/README.md.

## Intended targets

Desktop Windows/macOS/Linux/BSD, ARM and RISC-V SBCs, RTOS and embedded boards. Legacy CPU support depends on an available compiler backend and the C++ subset supported by that compiler.

## Toolchains

- GCC: https://gcc.gnu.org/
- Clang/LLVM: https://clang.llvm.org/
- Microsoft C++ Build Tools: https://visualstudio.microsoft.com/visual-cpp-build-tools/
- PlatformIO: https://platformio.org/

Install a compiler and target SDK matching the exact CPU, OS and ABI. Embedded builds also need the board package, linker scripts and flashing tools.

## Memory

The 1 KiB profile uses fixed arrays and immutable ROM/Flash resources. Avoid new, exceptions, RTTI, dynamic strings and dynamically growing STL containers. Use bounded buffers and measure stack depth. Framework, OS and driver memory is reported separately. See ../MEMORY.md.

Use native terminal key events on desktops; map buttons, GPIO or encoders on embedded systems. See ../INPUT.md.


## Current implementation boundary

A C++17 terminal reference is present at `src/main.cpp` with `CMakeLists.txt`; build/runtime verification remains pending. The only C++ implementation currently present is the separate ESP32-S3 prototype under [ESP/CPP](../ESP/CPP/README.md). It uses Arduino/M5Unified and is not evidence that the generic Windows/macOS/Linux/BSD, ARM or RISC-V ports exist.

For each future target, record the exact compiler version, target triple/ABI, CPU ISA and endianness, OS/RTOS or bare-metal environment, SDK, linker script/sysroot, package installation, build/run commands and tested hardware/emulator. Avoid assuming that a C++ compiler backend for an ISA automatically makes this application portable to that system.

The ESP32-S3 prototype currently exceeds the 1 KiB Cat-owned RAM limit; see its explicit [memory report](../ESP/CPP/README.md).


## Source status

The generic C++ port remains planned; the separate ESP32-S3 prototype is the only current C++ source. A future desktop reference should stream canonical resources, use bounded row buffers and implement best-effort `CRUSH.log` diagnostics. Do not infer generic desktop support from the ESP firmware.


## Build and run

From the repository root: `cmake -S PORTS/CPP -B build/cat-cpp`, then `cmake --build build/cat-cpp`, then `./build/cat-cpp/cat-cpp`.

The default resource is `RES/TEXT/3Df.txt` (Main). Pass `RES/TEXT/3Df2.txt` as the first argument to play Mini. Press Q or Esc to stop. The renderer clips output to detected terminal dimensions, including 10×20 terminals.

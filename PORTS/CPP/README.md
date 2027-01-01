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

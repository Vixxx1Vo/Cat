# Cat firmware and pre-OS application roadmap

This is a roadmap, not a claim that Cat already runs on any listed firmware. Rust no_std remains the preferred shared animation core where a Rust target exists. Firmware-specific code supplies entry, console/display, input, timing, resource access and clean return. Where Rust has no supported target, use C, assembly or Forth while preserving CAT1 resources and behavior tests.

## 1. UEFI application backend

### Current repository implementation
A first `Rust_UEFI` x86_64 application source now exists at [Rust_UEFI/](Rust_UEFI/README.md). It uses the UEFI text console and timer service to stream the embedded Main frames. CI is configured to build the PE/COFF image. It has not yet been boot-tested in OVMF/QEMU or on physical vendor firmware; IA32/AArch64 builds, GOP, keyboard input and filesystem-backed CAT1 loading remain next steps.



### Rust UEFI targets currently documented
- i686-unknown-uefi
- x86_64-unknown-uefi
- aarch64-unknown-uefi

Rust documents these as Tier 2 UEFI targets. They support no_std and produce PE/COFF EFI images; std support is incomplete/new. Use the efiapi calling convention for firmware interfaces. The current Rust target list does not include RISC-V or LoongArch UEFI.

### Architecture plan
| Architecture | Strategy | Status |
|---|---|---|
| IA32 / x86 32-bit | Rust i686-unknown-uefi or EDK II C | PLANNED |
| x86_64 | Rust x86_64-unknown-uefi or EDK II C | PLANNED |
| AArch64 | Rust aarch64-unknown-uefi or EDK II C | PLANNED |
| RISC-V 64 | EDK II RISC-V platform/toolchain; Rust target needs separate verification | RESEARCH |
| LoongArch64 | Verify current EDK II platform/toolchain; no Rust UEFI target listed | RESEARCH |
| ARM32 / IA64 / other | Only with a verified firmware platform and compiler target | RESEARCH |

### EFI backend requirements
- Build a statically linked PE/COFF .efi application with the correct machine type and EFI subsystem.
- Use UEFI System Table, Boot Services and protocols; do not assume PC BIOS interrupts.
- Start with Simple Text Output; add GOP framebuffer as a separate backend.
- Use Simple Text Input / Input Ex protocols with timeouts and fallback.
- Load CAT1 resources via Simple File System where available; also provide an embedded-resource smoke build.
- Use UEFI timer/event services for frame pacing.
- Return cleanly to firmware when possible.
- Do not assume UEFI Shell is installed or exposed. A platform can load EFI apps through its boot manager or removable media without an interactive shell.
- Validate Secure Boot policy, signing, architecture match and filesystem support separately.

### Firmware families in scope
These are firmware products/implementations, not CPU architectures. One compatible EFI binary may work across vendors, but each family needs validation:
- AMI Aptio III, IV and V.
- Phoenix SecureCore and TrustedCore.
- InsydeH2O.
- TianoCore EDK II.
- Project Mu.
- OVMF under QEMU (first automated target).
- Apple EFI / UEFI (separate compatibility testing; do not assume identical launch paths on every Mac).

First milestone: OVMF + QEMU x86_64, then IA32 and AArch64. Physical vendor machines come later.

## 2. Open-source firmware and payloads

### coreboot
coreboot initializes hardware and transfers control to a payload; it is not a universal application API.
- coreboot + SeaBIOS: use the PC BIOS-compatible interface after SeaBIOS starts.
- coreboot + TianoCore/EDK II: use the UEFI app backend.
- coreboot + GRUB: package as a supported GRUB payload/module or chainload a suitable executable; this is not automatically a UEFI app.
- coreboot + LinuxBoot: run Cat in LinuxBoot userspace/initramfs, not as a native BIOS app.
- coreboot native ELF payload: only with a documented board-specific payload ABI and startup contract.

### U-Boot
Maintain two backends:
- U-Boot native standalone application using its documented API/ABI and board console/input facilities.
- U-Boot's UEFI implementation using the EFI app backend, only on architectures supported by that build.

U-Boot documents ARC, ARM, m68k, MicroBlaze, MIPS, Nios II, PowerPC, RISC-V, Sandbox, SuperH, x86 and Xtensa. This is a candidate list, not proof every board exposes identical app interfaces.

### Open Firmware / IEEE 1275
- Forth client interface is a distinct implementation path.
- Use firmware display, keyboard and device-tree services where present.
- Prioritize historical PowerPC and SPARC machines with actual Open Firmware implementations.
- A Forth-native Cat can be a separate port if Rust cannot be hosted in the interpreter.

### LinuxBoot
LinuxBoot is a Linux kernel/initramfs-based firmware environment or payload, not a new ISA or universal standalone EFI API. Cat can run as a small Linux userspace program where userspace and console facilities exist.

### Libreboot
Libreboot is a firmware distribution/configuration. The usable application path depends on the selected payload (for example GRUB or SeaBIOS) and supported board. Validate payload-specific behavior, not a fictional Libreboot ABI.

## 3. Legacy PC BIOS and emulator environments
- Legacy IBM PC BIOS: separate 16-bit real-mode startup and video/input backend. Do not reuse a normal protected-mode Rust executable.
- SeaBIOS: use the legacy BIOS interface or a coreboot payload route.
- Bochs BIOS: validate in Bochs' emulated x86 PC environment; Bochs is an x86 emulator with its own BIOS, not a firmware ABI for other CPUs.
- QEMU machine models and firmware images must be pinned in CI.

Initial Legacy BIOS port: tiny 16-bit boot-sector/second-stage assembly program. It can load a larger Cat image from disk, enter a known video mode and use BIOS keyboard/video interrupts. The 512-byte boot-sector limit means the full renderer/resources cannot simply fit in one sector.

## 4. Firmware backend contract
Every backend must document:
1. Entry point and exact binary/container format.
2. CPU mode, ABI, calling convention and stack requirements.
3. Memory map and safe scratch/stack region.
4. Text/framebuffer output and dimensions/pixel format.
5. Keyboard/button input and non-blocking polling.
6. Monotonic timer/frame pacing source.
7. Resource loading or embedded CAT1 resource.
8. Exit/return/reboot behavior.
9. Error reporting and bounded logging (no assumption writable filesystem exists).
10. Emulator and hardware test evidence.

## 5. CI validation order
1. UEFI x86_64 under QEMU + OVMF: verify PE/COFF machine type, load, render, input and clean exit.
2. UEFI IA32 under matching OVMF build.
3. UEFI AArch64 under QEMU AArch64 + AAVMF/EDK II firmware.
4. RISC-V UEFI after pinning EDK II platform package and QEMU machine/firmware.
5. U-Boot sandbox/native application smoke test, then a QEMU board.
6. coreboot + SeaBIOS and coreboot + EDK II payload tests under QEMU.
7. Legacy BIOS 16-bit image under QEMU/SeaBIOS and Bochs.
8. Open Firmware Forth tests with an actual IEEE 1275 implementation/emulator.
9. Physical vendor firmware validation, recording model, firmware version, CPU architecture and boot path.

## 6. Firmware-specific status
In addition to the common statuses in PORTS/README.md, record:
- FIRMWARE-BUILD — image built for the target firmware ABI.
- FIRMWARE-LOAD — firmware accepted and loaded the image.
- FIRMWARE-RUNTIME — Cat rendered and accepted input.
- FIRMWARE-RETURN — Cat exited without wedging or rebooting the machine.

A successful .efi link does not prove a laptop's firmware will load it. Setup UI, Shell availability, Secure Boot policy, filesystem drivers and boot-manager behavior are separate tests.

## References
- Rust UEFI target: https://doc.rust-lang.org/rustc/platform-support/unknown-uefi.html
- TianoCore EDK II: https://github.com/tianocore/edk2
- TianoCore Rust/memory safety: https://www.tianocore.org/tianocore-wiki.github.io/reference/rust_and_memory_safety.html
- UEFI specifications: https://uefi.org/specifications
- RISC-V UEFI protocols: https://docs.riscv.org/reference/uefi/index.html
- coreboot payloads: https://doc.coreboot.org/payloads.html
- coreboot FAQ: https://doc.coreboot.org/getting_started/faq.html
- U-Boot: https://docs.u-boot.org/en/latest/
- LinuxBoot FAQ: https://www.linuxboot.org/page/faq/
- Open Firmware: https://www.openfirmware.info/
- ca65: https://cc65.github.io/doc/ca65.html
- Bochs: https://bochs.sourceforge.io/

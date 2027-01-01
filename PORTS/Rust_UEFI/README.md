# Cat — Rust UEFI application

**Port ID:** `Rust_UEFI`  
**Language:** Rust `no_std`  
**Target:** `x86_64-unknown-uefi` (PE/COFF EFI application)  
**Status:** source present; build and firmware runtime verification pending.

This is a pre-OS application, not a Linux/Windows process and not a BIOS executable. It uses UEFI Simple Text Output and the UEFI Boot Services stall interface. The Main animation is compiled into the EFI image as read-only data and streamed frame-by-frame; no whole-animation decompression or heap allocation is used.

## Build

Requirements: Rust 1.95+ and rustup.

```sh
sh RUN/build.sh

To launch the built image in QEMU + OVMF (requires QEMU and OVMF packages):

```sh
sh RUN/run-qemu.sh
```

This creates a temporary FAT EFI System Partition in `build/` and places the application at `EFI/BOOT/BOOTX64.EFI`.
```

Output: `RES/WORK/target/x86_64-unknown-uefi/release/cat_uefi.efi`.

To test in firmware, place the image on a FAT EFI System Partition at `EFI/BOOT/BOOTX64.EFI` for removable-media fallback boot, or launch it from a UEFI Shell if that firmware exposes one. A UEFI Shell is not guaranteed to be installed or user-visible.

## Architecture scope

The same Rust source is intended to build for `i686-unknown-uefi` and `aarch64-unknown-uefi` after target-specific CI is added. RISC-V UEFI exists in the UEFI ecosystem, but Rust currently does not list a RISC-V UEFI target triple; that path needs EDK II or another suitable toolchain/backend.

AMI Aptio, Phoenix SecureCore/TrustedCore, InsydeH2O, TianoCore EDK II, Project Mu, OVMF and Apple UEFI are firmware implementations, not separate CPU architectures. One UEFI image per machine architecture may be reusable, but each family needs separate validation for console protocols, Secure Boot policy, image loading and firmware quirks.

## Memory and limitations

Animation text is stored in the image's read-only data. Runtime iteration uses borrowed string slices. This is not yet a measured 1 KiB or 24 KiB build. UEFI firmware, boot services and console-driver allocations are external to Cat-owned memory and must be reported separately. Current backend is text-console only; GOP graphics, filesystem loading and key handling are future work.

No physical firmware or OVMF runtime test is claimed yet.

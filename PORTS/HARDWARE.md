# Hardware compatibility inventory

This document separates hardware that a host system may expose from hardware that Cat itself can control. Cat is an application/runtime, not a BIOS, memory controller, storage controller or universal device driver.

## System memory generations and classes

The compatibility model must be extensible and must not assume that one generation is directly interchangeable with another.

### Legacy volatile memory

- FPM DRAM (Fast Page Mode DRAM).
- EDO DRAM (Extended Data Out DRAM).
- SDR SDRAM (single-data-rate synchronous DRAM).
- Early DDR SDRAM and later DDR2, DDR3, DDR4 and DDR5.
- SRAM used for CPU caches and specialized on-chip storage.

### Current and future volatile memory

- LPDDR families used in mobile and low-power systems.
- GDDR families used primarily as graphics memory; not ordinary DIMM system RAM.
- HBM stacks used by accelerators and high-bandwidth systems; not interchangeable with DIMMs.
- DDR6 and future DDR6 ECC variants: **planned only**. Keep the metadata model ready for new generations, module types, ECC modes, SPD revisions and controller capabilities. Do not invent timing, voltage, pinout, initialization or SPD specifications before standards and real hardware are available.

### ECC, registered and persistent memory

- ECC UDIMM, ECC RDIMM and LRDIMM are distinct module/buffering classes.
- ECC mode and health telemetry are platform-dependent. A host may expose corrected/uncorrected error counters, patrol-scrub status or memory-health information, but Cat cannot enable ECC if firmware/controller support is absent.
- NVDIMM families and battery-/flash-backed persistent memory require platform-specific discovery and semantics.
- Intel Optane Persistent Memory (PMem) is persistent memory, not a DDR generation.
- PRAM may mean phase-change RAM (PCM) or be used loosely for persistent RAM. The project must record the exact technology and must not silently equate PRAM/PCM with Intel Optane PMem.
- Emerging MRAM, ReRAM and other non-volatile memory technologies are future metadata categories until exposed by a host platform.

**Important boundary:** Cat cannot detect every physical memory stick, read SPD on every machine, configure a DRAM controller, or make an unsupported DIMM work. It can report capacity, available-memory estimates, ECC status and persistent-memory information only through supported OS, firmware or vendor APIs. Missing telemetry means `UNKNOWN`, not `UNSUPPORTED`.

## Storage interfaces and media

The resource layer should work through the host filesystem or a board-specific storage provider. Candidate host-visible interfaces include:

- Legacy floppy and optical media where the host OS supports them.
- IDE/PATA and parallel SCSI.
- SATA and serial-attached SCSI (SAS).
- NVMe over PCIe.
- USB Mass Storage devices.
- CompactFlash (including ATA-compatible CF devices).
- SD/MMC cards.
- eMMC and UFS storage.

Small and old disks are valid resource hosts: a disk capacity of 2 GB or less is not itself a reason to reject Cat. The application must avoid reading the entire disk or all animation assets into RAM; open the selected resource, validate it, stream bounded chunks/rows and handle short reads.

Cat does not directly implement universal IDE/SCSI/SATA/SAS/NVMe/USB controllers. Enumeration, DMA, block I/O, filesystem drivers, boot support and power sequencing belong to firmware and the operating system. If the host cannot enumerate a disk, Cat cannot repair that hardware/firmware limitation.

## Runtime resilience requirements

- Bound every Cat-owned buffer and validate resource dimensions/counts before rendering.
- Treat allocation failure, missing files, truncated frames, short reads and I/O errors as normal recoverable conditions.
- Use bounded retries and timeouts only where the host API provides them; do not retry permanent media errors forever.
- Do not preallocate based on reported total RAM or disk capacity.
- Keep immutable assets in ROM/Flash/disk and render one frame/row at a time.
- Write best-effort diagnostics to `CRUSH.log` on writable filesystems; report when persistent logging is unavailable.
- Use compact error summaries below 50 terminal columns and full diagnostics at 50 columns or wider.
- Keep hardware-driver, OS, filesystem, runtime and display-buffer costs separate from Cat-owned RAM accounting.

## Capability record

A concrete platform adapter may report the following fields when available:

- CPU ISA, ABI, bitness and endianness.
- Total/available memory and memory class, if the OS exposes it.
- ECC capability, current state and error counters, if exposed.
- Persistent-memory regions, if exposed.
- Storage provider, filesystem, capacity and read-only state, if exposed.
- Resource read/seek capability and maximum safe chunk size.

Every field must support `UNKNOWN`. Do not infer a physical memory generation or storage bus from capacity alone.

## Verification levels

Use the repository's verification vocabulary: PLANNED, SOURCE-PRESENT, CONFIGURED, BUILD-VERIFIED, LINK-VERIFIED, EMULATOR-TESTED and HARDWARE-TESTED. A listed technology is a compatibility design target, not proof of working driver support. Record the exact machine, OS/firmware, compiler and test evidence for each verified adapter.

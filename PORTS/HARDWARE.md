# Hardware compatibility inventory

This document separates hardware that a host system may expose from hardware that Cat itself can control. Cat is an application/runtime, not a BIOS, memory controller, storage controller or universal device driver.

## System memory generations and classes

### Before plug-in RAM sticks: 1950s–1970s

- Magnetic-core memory was widely used as main memory in the 1950s–1970s. It is a real historical memory technology, but it is not a modern DIMM/SO-DIMM module and cannot be enumerated as a contemporary RAM stick.
- Magnetic drums and delay-line memories are historical storage/memory technologies, not interchangeable DRAM modules. Keep them as distinct legacy categories.
- Semiconductor SRAM and DRAM appeared during this era; actual board-level packaging and controller interfaces varied by machine.

### Physical module packaging (separate from memory technology)

- Early systems often used soldered chips, DIP packages or proprietary boards rather than user-swappable sticks.
- Later module families include SIPP, SIMM, DIMM and SO-DIMM. A module form factor does not identify its DRAM generation by itself.
- Cat must not claim to detect SPD timings, voltage, rank, live ECC state or slot population unless a supported OS/firmware API actually provides that information. The Linux adapter now reads SMBIOS/DMI Type 17 records when the firmware table is readable; this is firmware inventory, not direct SPD access.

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
- M.2 is a card/form-factor and connector specification, not a storage protocol: M.2 drives may use SATA or PCIe/NVMe. Report the negotiated transport/protocol, not merely the M.2 shape.
- USB Mass Storage devices.
- CompactFlash (including ATA-compatible CF devices).
- SD/MMC cards.
- eMMC and UFS storage.

Small and old disks are valid resource hosts: a disk capacity of 2 GB or less is not itself a reason to reject Cat. The application must avoid reading the entire disk or all animation assets into RAM; open the selected resource, validate it, stream bounded chunks/rows and handle short reads.

Linux host probing identifies the current working directory's mounted block-device transport when sysfs exposes an unambiguous path, including ATA/SATA, IDE/PATA, SCSI/SAS, NVMe, USB, MMC, virtio and Xen. Overlay, network and synthetic filesystems are classified separately or left UNKNOWN. Capacity, removable and rotational-media flags come from sysfs; latency and throughput are never fabricated. Other operating systems currently return UNKNOWN until native adapters are implemented.

The host adapter also exposes a bounded positional file reader (pread on Unix, seek_read on Windows) so concurrent file handles do not share a mutable seek cursor. The CLI command `cat --check-cat1 PATH` validates an external CAT1 resource without loading the entire file: a 256-byte I/O cache, 288-byte frame-offset directory and 255-byte row scratch buffer are reused. It validates all 72 frame records and probes one decoded row per non-empty frame. This is a storage validation path, not yet external-file playback.

Cat does not directly implement universal IDE/SCSI/SATA/SAS/NVMe/USB controllers. Enumeration, DMA, block I/O, filesystem drivers, boot support and power sequencing belong to firmware and the operating system. If the host cannot enumerate a disk, Cat cannot repair that hardware/firmware limitation.

## Runtime resilience requirements

- The shared Rust core defines a no_std capability contract in `RES/WORK/hardware.rs`: memory/ECC snapshots, an allocation-free per-module inventory model (technology separate from SIMM/DIMM/SO-DIMM and legacy packaging), storage transport metadata, a bounded adaptive buffer plan and a short-read-safe `ReadAt` interface. The std host adapter implements seek-based file reads and Linux mount/sysfs probing.
- The policy never allocates memory itself, never caches whole frames and keeps frame prefetch disabled by default. Unknown hardware selects the conservative profile.
- Slow/removable media may use a larger sequential I/O window, but the platform adapter must measure or identify its actual transport. Do not infer NVMe from an M.2 connector or infer DDR generation from capacity.
- A platform adapter should use native APIs where available; otherwise return `UNKNOWN`. Linux `/proc/meminfo` exposes system memory counters, while `MemAvailable` is an estimate and exists only on sufficiently recent kernels. Windows desktop applications can use `GlobalMemoryStatusEx`; its returned values are a volatile snapshot, not a reservation.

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

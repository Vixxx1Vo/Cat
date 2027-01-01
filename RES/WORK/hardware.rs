//! Allocation-free hardware capability and adaptive I/O policy.
//!
//! This module does not enumerate DIMMs or control memory/storage controllers.
//! Platform adapters populate snapshots using APIs exposed by the host OS,
//! firmware or board support package. Missing telemetry remains Unknown.

use core::cmp::min;

pub const MAX_CAT_OWNED_RAM: usize = 1024;
pub const DEFAULT_FRAME_RATE: u8 = 10;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MemoryKind {
    Unknown, MagneticCore, DrumOrDelayLine, Sram, Dram, Fpm, Edo, Sdram,
    Ddr, Ddr2, Ddr3, Ddr4, Ddr5, Ddr6Future, Lpddr, Gddr, Hbm,
    Nvdimm, PersistentMemory, Mram, Reram,
}

#/// Physical packaging is independent of the DRAM/SRAM technology.
/// Unknown is mandatory when firmware/OS does not expose a trustworthy inventory.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MemoryModuleFormFactor {
    Unknown, Soldered, Dip, Sip, Sipp, Simm, Dimm, SoDimm, FbDimm, Camm,
    ProprietaryBoard, CorePlane, Drum,
}

/// One OS/firmware-reported module. Cat never configures the memory controller.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MemoryModuleInfo {
    pub capacity_bytes: Option<u64>,
    pub technology: MemoryKind,
    pub form_factor: MemoryModuleFormFactor,
    pub ecc: EccState,
    pub registered: Option<bool>,
}

/// Borrowed, allocation-free inventory supplied by a platform adapter.
pub struct MemoryInventory<'a> {
    pub modules: &'a [MemoryModuleInfo],
}

impl MemoryInventory<'_> {
    pub fn module_count(&self) -> usize { self.modules.len() }

    pub fn total_reported_capacity(&self) -> Option<u64> {
        self.modules.iter().try_fold(0u64, |total, module| {
            total.checked_add(module.capacity_bytes?)
        })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EccState {
    Unknown, ReportedEnabled, ReportedDisabled,
    CorrectedErrorsAvailable, UncorrectedErrorsAvailable,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MemoryPressure { Unknown, Normal, Elevated, Critical }

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MemorySnapshot {
    pub kind: MemoryKind,
    pub total_bytes: Option<u64>,
    pub available_bytes: Option<u64>,
    pub process_limit_bytes: Option<u64>,
    pub pressure: MemoryPressure,
    pub ecc: EccState,
}

impl MemorySnapshot {
    pub const fn unknown() -> Self {
        Self {
            kind: MemoryKind::Unknown,
            total_bytes: None,
            available_bytes: None,
            process_limit_bytes: None,
            pressure: MemoryPressure::Unknown,
            ecc: EccState::Unknown,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StorageTransport {
    Unknown, Floppy, Optical, Pata, Scsi, Sata, Sas, NvmePcie,
    UsbMassStorage, CompactFlash, SdMmc, Emmc, Ufs, Network, RamDisk,
    VirtioBlock, XenBlock, FireWire,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StorageSnapshot {
    pub transport: StorageTransport,
    pub capacity_bytes: Option<u64>,
    pub read_only: Option<bool>,
    pub removable: Option<bool>,
    pub average_read_latency_us: Option<u32>,
    pub sequential_read_bytes_per_sec: Option<u64>,
    /// True for a rotating medium; never inferred from connector shape.
    pub rotational: Option<bool>,
}

impl StorageSnapshot {
    pub const fn unknown() -> Self {
        Self {
            transport: StorageTransport::Unknown,
            capacity_bytes: None,
            read_only: None,
            removable: None,
            average_read_latency_us: None,
            sequential_read_bytes_per_sec: None,
            rotational: None,
        }
    }
}

/// Conservative upper bounds for one runtime configuration.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RuntimePlan {
    pub cat_owned_budget_bytes: u16,
    pub row_buffer_bytes: u16,
    pub io_buffer_bytes: u16,
    pub frame_cache_frames: u8,
    pub prefetch_frames: u8,
    pub target_fps: u8,
    pub stream_resources: bool,
}

impl RuntimePlan {
    pub const fn minimum() -> Self {
        Self {
            cat_owned_budget_bytes: 256,
            row_buffer_bytes: 32,
            io_buffer_bytes: 32,
            frame_cache_frames: 0,
            prefetch_frames: 0,
            target_fps: DEFAULT_FRAME_RATE,
            stream_resources: true,
        }
    }
}

/// Selects bounded buffers without assuming reported RAM is allocatable.
/// Unknown telemetry deliberately selects the conservative path.
pub fn plan_runtime(memory: MemorySnapshot, storage: StorageSnapshot) -> RuntimePlan {
    let low_available = match memory.available_bytes {
        Some(bytes) => bytes < 256 * 1024,
        None => true,
    };
    let modest_available = match memory.available_bytes {
        Some(bytes) => bytes < 2 * 1024 * 1024,
        None => true,
    };

    let critical = memory.pressure == MemoryPressure::Critical || low_available;
    let constrained = critical
        || memory.pressure == MemoryPressure::Elevated
        || modest_available;

    let budget = if critical {
        256
    } else if constrained {
        512
    } else {
        MAX_CAT_OWNED_RAM as u16
    };

    let row_buffer: u16 = if critical { 32 } else if constrained { 64 } else { 128 };

    // Larger sequential chunks reduce repeated seeks on slow/removable media.
    // Unknown devices stay conservative; NVMe does not justify frame caching.
    let slow_or_removable = matches!(
        storage.transport,
        StorageTransport::Floppy
            | StorageTransport::Optical
            | StorageTransport::Pata
            | StorageTransport::Scsi
            | StorageTransport::UsbMassStorage
            | StorageTransport::CompactFlash
            | StorageTransport::SdMmc
    ) || storage.removable == Some(true)
        || storage.rotational == Some(true)
        || storage.average_read_latency_us.map(|latency| latency >= 10_000).unwrap_or(false);

    let latency_io = match storage.average_read_latency_us {
        Some(us) if us >= 10_000 => 256,
        Some(us) if us >= 1_000 => 128,
        Some(_) => 64,
        None if slow_or_removable => 256,
        None => 64,
    };
    let desired_io: u16 = if critical {
        32
    } else if constrained {
        64
    } else if storage.transport == StorageTransport::NvmePcie {
        128
    } else {
        latency_io
    };

    let allowed_buffers = budget.saturating_sub(64);
    let io_buffer = min(desired_io, allowed_buffers.saturating_sub(row_buffer));

    RuntimePlan {
        cat_owned_budget_bytes: budget,
        row_buffer_bytes: row_buffer,
        io_buffer_bytes: io_buffer,
        frame_cache_frames: 0,
        prefetch_frames: 0,
        target_fps: DEFAULT_FRAME_RATE,
        stream_resources: true,
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StorageError {
    Backend,
    UnexpectedEof,
    OffsetOverflow,
    InvalidReadCount,
}

/// Minimal random-access contract implemented by a filesystem or board driver.
/// Implementations may return short reads but must never write beyond out.
pub trait ReadAt {
    fn read_at(&mut self, offset: u64, out: &mut [u8]) -> Result<usize, StorageError>;
}

/// Fills a caller-owned buffer despite short reads. No heap allocation or
/// retry without progress is used.
pub fn read_exact_at<R: ReadAt>(
    reader: &mut R,
    offset: u64,
    output: &mut [u8],
) -> Result<(), StorageError> {
    let mut filled = 0usize;
    while filled < output.len() {
        let current_offset = offset
            .checked_add(filled as u64)
            .ok_or(StorageError::OffsetOverflow)?;
        let remaining = &mut output[filled..];
        let count = reader.read_at(current_offset, remaining)?;
        if count == 0 {
            return Err(StorageError::UnexpectedEof);
        }
        if count > remaining.len() {
            return Err(StorageError::InvalidReadCount);
        }
        filled += count;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    struct SliceReader<'a> {
        bytes: &'a [u8],
        max_chunk: usize,
    }

    impl ReadAt for SliceReader<'_> {
        fn read_at(&mut self, offset: u64, out: &mut [u8]) -> Result<usize, StorageError> {
            let start = usize::try_from(offset).map_err(|_| StorageError::OffsetOverflow)?;
            if start >= self.bytes.len() {
                return Ok(0);
            }
            let count = core::cmp::min(
                core::cmp::min(out.len(), self.max_chunk),
                self.bytes.len() - start,
            );
            out[..count].copy_from_slice(&self.bytes[start..start + count]);
            Ok(count)
        }
    }

    #[test]
    fn unknown_hardware_uses_bounded_conservative_plan() {
        let plan = plan_runtime(MemorySnapshot::unknown(), StorageSnapshot::unknown());
        assert_eq!(plan.cat_owned_budget_bytes, 256);
        assert_eq!(plan.row_buffer_bytes, 32);
        assert_eq!(plan.frame_cache_frames, 0);
        assert!(plan.stream_resources);
    }

    #[test]
    fn healthy_host_never_exceeds_one_kibibyte_budget() {
        let memory = MemorySnapshot {
            kind: MemoryKind::Ddr5,
            total_bytes: Some(32 * 1024 * 1024 * 1024),
            available_bytes: Some(8 * 1024 * 1024 * 1024),
            process_limit_bytes: None,
            pressure: MemoryPressure::Normal,
            ecc: EccState::Unknown,
        };
        let storage = StorageSnapshot {
            transport: StorageTransport::NvmePcie,
            capacity_bytes: Some(1_000_000_000_000),
            read_only: Some(false),
            removable: Some(false),
            average_read_latency_us: Some(80),
            sequential_read_bytes_per_sec: None,
            rotational: Some(false),
        };
        let plan = plan_runtime(memory, storage);
        assert!(plan.cat_owned_budget_bytes as usize <= MAX_CAT_OWNED_RAM);
        assert!(
            plan.row_buffer_bytes as usize + plan.io_buffer_bytes as usize + 64
                <= plan.cat_owned_budget_bytes as usize
        );
        assert_eq!(plan.frame_cache_frames, 0);
    }

    #[test]
    fn short_reads_are_completed_without_allocations() {
        let data = *b"CAT1-resource";
        let mut reader = SliceReader { bytes: &data, max_chunk: 3 };
        let mut output = [0u8; 13];
        read_exact_at(&mut reader, 0, &mut output).unwrap();
        assert_eq!(&output, &data);
    }

    #[test]
    fn truncated_storage_resource_returns_eof() {
        let data = *b"CAT";
        let mut reader = SliceReader { bytes: &data, max_chunk: 2 };
        let mut output = [0u8; 4];
        assert_eq!(
            read_exact_at(&mut reader, 0, &mut output),
            Err(StorageError::UnexpectedEof)
        );
    }

    #[test]
    fn empty_read_does_not_call_backend() {
        struct PanicReader;
        impl ReadAt for PanicReader {
            fn read_at(&mut self, _: u64, _: &mut [u8]) -> Result<usize, StorageError> {
                panic!("zero-length reads must not reach the backend");
            }
        }
        assert_eq!(read_exact_at(&mut PanicReader, 0, &mut []), Ok(()));
    }
}

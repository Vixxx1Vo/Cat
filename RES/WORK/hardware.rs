//! Allocation-free hardware capability and adaptive I/O policy.
//!
//! This module does not enumerate DIMMs or control memory/storage controllers.
//! Platform adapters populate snapshots using APIs exposed by the host OS,
//! firmware or board support package. Missing telemetry remains Unknown.

use core::cmp::min;
use crate::CAT1_GLYPHS;

pub const MAX_CAT_OWNED_RAM: usize = 1024;
pub const DEFAULT_FRAME_RATE: u8 = 10;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MemoryKind {
    Unknown, MagneticCore, DrumOrDelayLine, Sram, Dram, Fpm, Edo, Sdram,
    Ddr, Ddr2, Ddr3, Ddr4, Ddr5, Ddr6Future, Lpddr, Gddr, Hbm,
    Nvdimm, PersistentMemory, Mram, Reram,
}

/// Physical packaging is independent of the DRAM/SRAM technology.
/// Unknown is mandatory when firmware/OS does not expose a trustworthy inventory.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MemoryModuleFormFactor {
    Unknown, Soldered, Dip, Sip, Sipp, Simm, Dimm, SoDimm, Srimm, Rimm, FbDimm,
    Zip, Tsop, Die, Camm, ProprietaryBoard, CorePlane, Drum,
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
    VirtioBlock, XenBlock, FireWire, Loopback,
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
    InvalidFormat,
    BufferTooSmall,
}

/// Minimal random-access contract implemented by a filesystem or board driver.
/// Implementations may return short reads but must never write beyond out.
pub trait ReadAt {
    fn read_at(&mut self, offset: u64, out: &mut [u8]) -> Result<usize, StorageError>;
}

/// Maximum number of frames indexed by the bounded external-resource reader.
pub const MAX_INDEXED_FRAMES: usize = 72;

/// Fixed-size directory for a CAT1 file. The 72 u32 offsets occupy 288 bytes;
/// no frame data is cached and no heap allocation is performed.
pub struct PackedFileIndex {
    frame_offsets: [u32; MAX_INDEXED_FRAMES],
    file_len: u64,
}

fn cached_byte<R: ReadAt>(
    reader: &mut R,
    cache: &mut [u8],
    cache_start: &mut u64,
    cache_len: &mut usize,
    offset: u64,
) -> Result<u8, StorageError> {
    let cache_end = cache_start.checked_add(*cache_len as u64)
        .ok_or(StorageError::OffsetOverflow)?;
    if offset >= *cache_start && offset < cache_end {
        return Ok(cache[(offset - *cache_start) as usize]);
    }
    if cache.is_empty() {
        return Err(StorageError::BufferTooSmall);
    }
    *cache_start = offset;
    *cache_len = reader.read_at(offset, cache)?;
    if *cache_len > cache.len() {
        return Err(StorageError::InvalidReadCount);
    }
    if *cache_len == 0 {
        return Err(StorageError::UnexpectedEof);
    }
    Ok(cache[0])
}

impl PackedFileIndex {
    /// Validates and indexes a CAT1 file in one sequential pass.
    /// Caller supplies a small reusable I/O cache (256 bytes is a good default).
    pub fn build<R: ReadAt>(
        reader: &mut R,
        file_len: u64,
        cache: &mut [u8],
    ) -> Result<Self, StorageError> {
        if file_len < 6 || file_len > u32::MAX as u64 || cache.is_empty() {
            return Err(StorageError::InvalidFormat);
        }
        let mut cache_start = u64::MAX;
        let mut cache_len = 0usize;
        let mut header = [0u8; 6];
        for (index, byte) in header.iter_mut().enumerate() {
            *byte = cached_byte(reader, cache, &mut cache_start, &mut cache_len, index as u64)?;
        }
        if &header[..4] != b"CAT1"
            || header[4] as usize != MAX_INDEXED_FRAMES
            || header[5] as usize != CAT1_GLYPHS.len()
        {
            return Err(StorageError::InvalidFormat);
        }

        let mut result = Self { frame_offsets: [0; MAX_INDEXED_FRAMES], file_len };
        let mut offset = 6u64;
        for frame in 0..MAX_INDEXED_FRAMES {
            result.frame_offsets[frame] =
                u32::try_from(offset).map_err(|_| StorageError::OffsetOverflow)?;
            let height = cached_byte(reader, cache, &mut cache_start, &mut cache_len, offset)?;
            offset = offset.checked_add(1).ok_or(StorageError::OffsetOverflow)?;
            for _ in 0..height {
                let width = cached_byte(reader, cache, &mut cache_start, &mut cache_len, offset)? as usize;
                offset = offset.checked_add(1).ok_or(StorageError::OffsetOverflow)?;
                let mut decoded = 0usize;
                while decoded < width {
                    let count = cached_byte(reader, cache, &mut cache_start, &mut cache_len, offset)? as usize;
                    let glyph_offset = offset.checked_add(1).ok_or(StorageError::OffsetOverflow)?;
                    let glyph = cached_byte(reader, cache, &mut cache_start, &mut cache_len, glyph_offset)?;
                    if count == 0 || glyph as usize >= CAT1_GLYPHS.len() {
                        return Err(StorageError::InvalidFormat);
                    }
                    decoded = decoded.checked_add(count).ok_or(StorageError::OffsetOverflow)?;
                    if decoded > width {
                        return Err(StorageError::InvalidFormat);
                    }
                    offset = offset.checked_add(2).ok_or(StorageError::OffsetOverflow)?;
                }
            }
        }
        if offset != file_len {
            return Err(StorageError::InvalidFormat);
        }
        Ok(result)
    }

    pub const fn file_len(&self) -> u64 {
        self.file_len
    }

    pub fn frame_height<R: ReadAt>(
        &self,
        reader: &mut R,
        cache: &mut [u8],
        frame_index: usize,
    ) -> Result<usize, StorageError> {
        if frame_index >= MAX_INDEXED_FRAMES || cache.is_empty() {
            return Err(StorageError::InvalidFormat);
        }
        let mut cache_start = u64::MAX;
        let mut cache_len = 0usize;
        cached_byte(
            reader,
            cache,
            &mut cache_start,
            &mut cache_len,
            self.frame_offsets[frame_index] as u64,
        )
        .map(|height| height as usize)
    }

    /// Decodes one requested row from external storage into caller-owned memory.
    /// The caller reuses both the I/O cache and row buffer between calls.
    pub fn decode_row<R: ReadAt>(
        &self,
        reader: &mut R,
        cache: &mut [u8],
        frame_index: usize,
        row_index: usize,
        output: &mut [u8],
    ) -> Result<usize, StorageError> {
        if frame_index >= MAX_INDEXED_FRAMES || cache.is_empty() {
            return Err(StorageError::InvalidFormat);
        }
        let mut cache_start = u64::MAX;
        let mut cache_len = 0usize;
        let mut offset = self.frame_offsets[frame_index] as u64;
        let height = cached_byte(reader, cache, &mut cache_start, &mut cache_len, offset)? as usize;
        offset = offset.checked_add(1).ok_or(StorageError::OffsetOverflow)?;
        if row_index >= height {
            return Err(StorageError::InvalidFormat);
        }

        for row in 0..=row_index {
            let width = cached_byte(reader, cache, &mut cache_start, &mut cache_len, offset)? as usize;
            offset = offset.checked_add(1).ok_or(StorageError::OffsetOverflow)?;
            if row == row_index && output.len() < width {
                return Err(StorageError::BufferTooSmall);
            }
            let mut written = 0usize;
            while written < width {
                let count = cached_byte(reader, cache, &mut cache_start, &mut cache_len, offset)? as usize;
                let glyph_offset = offset.checked_add(1).ok_or(StorageError::OffsetOverflow)?;
                let glyph = cached_byte(reader, cache, &mut cache_start, &mut cache_len, glyph_offset)? as usize;
                if count == 0 || glyph >= CAT1_GLYPHS.len() {
                    return Err(StorageError::InvalidFormat);
                }
                let end = written.checked_add(count).ok_or(StorageError::OffsetOverflow)?;
                if end > width {
                    return Err(StorageError::InvalidFormat);
                }
                if row == row_index {
                    output[written..end].fill(CAT1_GLYPHS[glyph]);
                }
                written = end;
                offset = offset.checked_add(2).ok_or(StorageError::OffsetOverflow)?;
            }
            if row == row_index {
                return Ok(width);
            }
        }
        Err(StorageError::InvalidFormat)
    }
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
    fn external_cat1_index_validates_and_decodes_with_bounded_buffers() {
        let mut bytes = [0u8; 294];
        bytes[..6].copy_from_slice(b"CAT1\x48\x08");
        for frame in 0..MAX_INDEXED_FRAMES {
            let start = 6 + frame * 4;
            bytes[start] = 1;      // height
            bytes[start + 1] = 3;  // row width
            bytes[start + 2] = 3;  // run length
            bytes[start + 3] = 1;  // '^'
        }
        let mut reader = SliceReader { bytes: &bytes, max_chunk: 7 };
        let mut cache = [0u8; 16];
        let index = PackedFileIndex::build(&mut reader, bytes.len() as u64, &mut cache).unwrap();
        assert_eq!(index.file_len(), 294);
        let mut row = [0u8; 8];
        let width = index.decode_row(&mut reader, &mut cache, 71, 0, &mut row).unwrap();
        assert_eq!(width, 3);
        assert_eq!(&row[..width], b"^^^");
    }

    #[test]
    fn external_cat1_rejects_trailing_or_malformed_data() {
        let mut bytes = [0u8; 295];
        bytes[..6].copy_from_slice(b"CAT1\x48\x08");
        for frame in 0..MAX_INDEXED_FRAMES {
            let start = 6 + frame * 4;
            bytes[start] = 1;
            bytes[start + 1] = 1;
            bytes[start + 2] = 1;
            bytes[start + 3] = 1;
        }
        let mut reader = SliceReader { bytes: &bytes, max_chunk: 32 };
        let mut cache = [0u8; 32];
        assert!(matches!(PackedFileIndex::build(&mut reader, bytes.len() as u64, &mut cache),
            Err(StorageError::InvalidFormat)));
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

//! Standard-library host probes for the desktop frontend.
//! Unsupported fields remain Unknown; this module never reads SPD or issues
//! raw controller commands.

use crate::hardware::{EccState, MemoryKind, MemoryModuleFormFactor, MemoryModuleInfo, MemoryPressure, MemorySnapshot, StorageSnapshot};


/// Parses SMBIOS Type 17 (Memory Device) records. The table is firmware-provided
/// inventory, not live SPD telemetry or proof that a controller has enabled ECC.
#[cfg(target_os = "linux")]
fn parse_smbios_memory_devices(table: &[u8]) -> Vec<MemoryModuleInfo> {
    let mut modules = Vec::new();
    let mut offset = 0usize;

    while offset.checked_add(4).map(|end| end <= table.len()).unwrap_or(false) {
        let structure_type = table[offset];
        let length = table[offset + 1] as usize;
        if length < 4 || offset.checked_add(length).map(|end| end > table.len()).unwrap_or(true) {
            break;
        }
        if structure_type == 127 {
            break;
        }

        let formatted = &table[offset..offset + length];
        let mut strings_end = offset + length;
        while strings_end + 1 < table.len()
            && !(table[strings_end] == 0 && table[strings_end + 1] == 0)
        {
            strings_end += 1;
        }
        let next = if strings_end + 1 < table.len() {
            strings_end + 2
        } else {
            table.len()
        };

        if structure_type == 17 && length >= 21 && modules.len() < 64 {
            let size = u16::from_le_bytes([formatted[12], formatted[13]]);
            if size != 0 {
                let capacity_bytes = if size == 0x7fff && length >= 32 {
                    let extended = u32::from_le_bytes([
                        formatted[28], formatted[29], formatted[30], formatted[31],
                    ]) & 0x7fff_ffff;
                    (extended as u64).checked_mul(1024 * 1024)
                } else if size == 0xffff {
                    None
                } else if size & 0x8000 != 0 {
                    ((size & 0x7fff) as u64).checked_mul(1024)
                } else {
                    (size as u64).checked_mul(1024 * 1024)
                };

                let form_factor = match formatted[14] {
                    3 => MemoryModuleFormFactor::Simm,
                    4 => MemoryModuleFormFactor::Sip,
                    5 | 11 => MemoryModuleFormFactor::Soldered,
                    6 => MemoryModuleFormFactor::Dip,
                    7 => MemoryModuleFormFactor::Zip,
                    8 => MemoryModuleFormFactor::ProprietaryBoard,
                    9 => MemoryModuleFormFactor::Dimm,
                    10 => MemoryModuleFormFactor::Tsop,
                    12 => MemoryModuleFormFactor::Rimm,
                    13 => MemoryModuleFormFactor::SoDimm,
                    14 => MemoryModuleFormFactor::Srimm,
                    15 => MemoryModuleFormFactor::FbDimm,
                    16 => MemoryModuleFormFactor::Die,
                    17 => MemoryModuleFormFactor::Camm,
                    _ => MemoryModuleFormFactor::Unknown,
                };
                let technology = match formatted[18] {
                    3 => MemoryKind::Dram,
                    6 => MemoryKind::Sram,
                    15 => MemoryKind::Sdram,
                    18 => MemoryKind::Ddr,
                    19 => MemoryKind::Ddr2,
                    21 => MemoryKind::Ddr3,
                    23 => MemoryKind::Ddr4,
                    24..=27 | 32 => MemoryKind::Lpddr,
                    29..=30 | 33 => MemoryKind::Hbm,
                    31 => MemoryKind::Ddr5,
                    _ => MemoryKind::Unknown,
                };
                modules.push(MemoryModuleInfo {
                    capacity_bytes,
                    technology,
                    form_factor,
                    // Type 17 width fields describe module wiring, not current
                    // controller ECC mode or live error-correction health.
                    ecc: EccState::Unknown,
                    registered: None,
                });
            }
        }

        if next <= offset {
            break;
        }
        offset = next;
    }
    modules
}

/// Returns the physical module inventory when the host exposes SMBIOS/DMI.
/// Empty means unavailable; it does not mean that no RAM modules are installed.
#[cfg(target_os = "linux")]
pub fn memory_modules() -> Vec<MemoryModuleInfo> {
    use std::io::Read;
    let Ok(file) = std::fs::File::open("/sys/firmware/dmi/tables/DMI") else {
        return Vec::new();
    };
    let mut bytes = Vec::new();
    if file.take(1024 * 1024 + 1).read_to_end(&mut bytes).is_err() || bytes.len() > 1024 * 1024 {
        return Vec::new();
    }
    parse_smbios_memory_devices(&bytes)
}

#[cfg(not(target_os = "linux"))]
pub fn memory_modules() -> Vec<MemoryModuleInfo> {
    Vec::new()
}

#[cfg(target_os = "linux")]
fn parse_meminfo_kib(contents: &str, key: &str) -> Option<u64> {
    contents.lines().find_map(|line| {
        let mut fields = line.split_whitespace();
        if fields.next()? != key { return None; }
        let value = fields.next()?.parse::<u64>().ok()?;
        match fields.next().unwrap_or("kB") {
            "kB" => value.checked_mul(1024),
            "B" => Some(value),
            _ => None,
        }
    })
}

#[cfg(target_os = "linux")]
fn cgroup_memory_limit() -> Option<(u64, u64)> {
    let limit = std::fs::read_to_string("/sys/fs/cgroup/memory.max").ok()?;
    let current = std::fs::read_to_string("/sys/fs/cgroup/memory.current").ok()?;
    let limit = limit.trim().parse::<u64>().ok()?;
    let current = current.trim().parse::<u64>().ok()?;
    if limit >= (1u64 << 60) { return None; }
    Some((limit, current))
}

#[cfg(target_os = "linux")]
fn cgroup_v1_memory_limit() -> Option<(u64, u64)> {
    let limit = std::fs::read_to_string("/sys/fs/cgroup/memory/memory.limit_in_bytes").ok()?.trim().parse::<u64>().ok()?;
    let current = std::fs::read_to_string("/sys/fs/cgroup/memory/memory.usage_in_bytes").ok()?.trim().parse::<u64>().ok()?;
    if limit >= (1u64 << 60) { return None; }
    Some((limit, current))
}

#[cfg(target_os = "linux")]
fn pressure(available: u64, reference: u64) -> MemoryPressure {
    if reference == 0 { MemoryPressure::Unknown }
    else if available < reference / 20 { MemoryPressure::Critical }
    else if available < reference / 7 { MemoryPressure::Elevated }
    else { MemoryPressure::Normal }
}

#[cfg(target_os = "linux")]
pub fn memory_snapshot() -> MemorySnapshot {
    let Ok(meminfo) = std::fs::read_to_string("/proc/meminfo") else {
        return MemorySnapshot::unknown();
    };
    let Some(total) = parse_meminfo_kib(&meminfo, "MemTotal:") else {
        return MemorySnapshot::unknown();
    };
    let Some(mut available) = parse_meminfo_kib(&meminfo, "MemAvailable:")
        .or_else(|| parse_meminfo_kib(&meminfo, "MemFree:")) else {
        return MemorySnapshot::unknown();
    };

    let mut process_limit = None;
    if let Some((limit, current)) = cgroup_memory_limit().or_else(cgroup_v1_memory_limit) {
        process_limit = Some(limit);
        available = core::cmp::min(available, limit.saturating_sub(current));
    }

    MemorySnapshot {
        kind: MemoryKind::Unknown,
        total_bytes: Some(total),
        available_bytes: Some(available),
        process_limit_bytes: process_limit,
        pressure: pressure(available, process_limit.unwrap_or(total)),
        ecc: EccState::Unknown,
    }
}

#[cfg(target_os = "windows")]
#[repr(C)]
struct MemoryStatusEx {
    length: u32,
    memory_load: u32,
    total_phys: u64,
    avail_phys: u64,
    total_page_file: u64,
    avail_page_file: u64,
    total_virtual: u64,
    avail_virtual: u64,
    avail_extended_virtual: u64,
}

#[cfg(target_os = "windows")]
#[link(name = "kernel32")]
extern "system" {
    fn GlobalMemoryStatusEx(buffer: *mut MemoryStatusEx) -> i32;
}

#[cfg(target_os = "windows")]
pub fn memory_snapshot() -> MemorySnapshot {
    let mut status = MemoryStatusEx {
        length: core::mem::size_of::<MemoryStatusEx>() as u32,
        memory_load: 0,
        total_phys: 0,
        avail_phys: 0,
        total_page_file: 0,
        avail_page_file: 0,
        total_virtual: 0,
        avail_virtual: 0,
        avail_extended_virtual: 0,
    };
    // Windows XP and later. The legacy Windows 95 BASIC port uses its own runtime.
    if unsafe { GlobalMemoryStatusEx(&mut status) } == 0 {
        return MemorySnapshot::unknown();
    }
    let pressure = if status.total_phys == 0 { MemoryPressure::Unknown }
        else if status.avail_phys < status.total_phys / 20 { MemoryPressure::Critical }
        else if status.avail_phys < status.total_phys / 7 { MemoryPressure::Elevated }
        else { MemoryPressure::Normal };
    MemorySnapshot {
        kind: MemoryKind::Unknown,
        total_bytes: Some(status.total_phys),
        available_bytes: Some(status.avail_phys),
        process_limit_bytes: Some(status.avail_virtual),
        pressure,
        ecc: EccState::Unknown,
    }
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
pub fn memory_snapshot() -> MemorySnapshot {
    MemorySnapshot::unknown()
}

/// No transport is reported until a platform adapter can identify the backing
/// device without guessing from its connector or form factor.
pub fn storage_snapshot() -> StorageSnapshot {
    StorageSnapshot::unknown()
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    #[test]
    fn parses_smbios_dimm_capacity_and_type() {
        let mut table = [0u8; 36];
        table[0] = 17;
        table[1] = 34;
        table[12..14].copy_from_slice(&8192u16.to_le_bytes());
        table[14] = 9;
        table[18] = 23;
        let modules = super::parse_smbios_memory_devices(&table);
        assert_eq!(modules.len(), 1);
        assert_eq!(modules[0].capacity_bytes, Some(8192 * 1024 * 1024));
        assert_eq!(modules[0].technology, crate::hardware::MemoryKind::Ddr4);
        assert_eq!(modules[0].form_factor, crate::hardware::MemoryModuleFormFactor::Dimm);
        assert_eq!(modules[0].ecc, crate::hardware::EccState::Unknown);
    }

    #[test]
    fn skips_empty_smbios_memory_slots() {
        let mut table = [0u8; 36];
        table[0] = 17;
        table[1] = 34;
        table[12..14].copy_from_slice(&0u16.to_le_bytes());
        assert!(super::parse_smbios_memory_devices(&table).is_empty());
    }

    #[test]
    fn parses_linux_meminfo_units() {
        let text = "MemTotal:       16384 kB\nMemAvailable:    8192 kB\n";
        assert_eq!(super::parse_meminfo_kib(text, "MemTotal:"), Some(16 * 1024 * 1024));
        assert_eq!(super::parse_meminfo_kib(text, "MemAvailable:"), Some(8 * 1024 * 1024));
    }
}


#[cfg(target_os = "linux")]
fn unescape_mount_field(value: &str) -> String {
    value.replace("\\040", " ").replace("\\011", "\t")
        .replace("\\012", "\n").replace("\\134", "\\")
}

#[cfg(target_os = "linux")]
fn linux_mount_for(path: &std::path::Path) -> Option<(String, String, bool)> {
    use std::path::PathBuf;
    let contents = std::fs::read_to_string("/proc/self/mountinfo").ok()?;
    let mut best: Option<(usize, String, String, bool)> = None;
    for line in contents.lines() {
        let Some((left, right)) = line.split_once(" - ") else { continue; };
        let fields: Vec<&str> = left.split_whitespace().collect();
        let right_fields: Vec<&str> = right.split_whitespace().collect();
        if fields.len() < 6 || right_fields.len() < 2 { continue; }
        let mount_point = PathBuf::from(unescape_mount_field(fields[4]));
        if !path.starts_with(&mount_point) { continue; }
        let depth = mount_point.components().count();
        let read_only = fields[5].split(',').any(|option| option == "ro");
        if best.as_ref().map(|item| depth > item.0).unwrap_or(true) {
            best = Some((depth, fields[2].to_string(), right_fields[0].to_string(), read_only));
        }
    }
    best.map(|(_, device, fs_type, read_only)| (device, fs_type, read_only))
}

#[cfg(target_os = "linux")]
fn linux_block_metadata(device: &str) -> (crate::hardware::StorageTransport, Option<u64>, Option<bool>, Option<bool>) {
    use crate::hardware::StorageTransport;
    let link = std::path::Path::new("/sys/dev/block").join(device);
    let Ok(real_path) = std::fs::canonicalize(link) else {
        return (StorageTransport::Unknown, None, None, None);
    };
    let path_text = real_path.to_string_lossy().to_ascii_lowercase();
    let transport = if path_text.contains("zram") {
        StorageTransport::RamDisk
    } else if path_text.contains("loop") {
        StorageTransport::Loopback
    } else if path_text.contains("nbd") {
        StorageTransport::Network
    } else if path_text.contains("nvme") {
        StorageTransport::NvmePcie
    } else if path_text.contains("/ata") || path_text.contains("sata") {
        StorageTransport::Sata
    } else if path_text.contains("/ide") {
        StorageTransport::Pata
    } else if path_text.contains("/usb") {
        StorageTransport::UsbMassStorage
    } else if path_text.contains("/ufs") {
        StorageTransport::Ufs
    } else if path_text.contains("/mmc") {
        StorageTransport::SdMmc
    } else if path_text.contains("/sas") {
        StorageTransport::Sas
    } else if path_text.contains("/virtio") {
        StorageTransport::VirtioBlock
    } else if path_text.contains("/xen") {
        StorageTransport::XenBlock
    } else if path_text.contains("/firewire") || path_text.contains("/ieee1394") {
        StorageTransport::FireWire
    } else if path_text.contains("/scsi") || real_path.file_name()
        .map(|name| name.to_string_lossy().starts_with("sd")).unwrap_or(false) {
        StorageTransport::Scsi
    } else {
        StorageTransport::Unknown
    };
    let Some(name) = real_path.file_name().map(|name| name.to_string_lossy().into_owned()) else {
        return (transport, None, None, None);
    };
    let class_path = std::path::Path::new("/sys/class/block").join(name);
    let transport = if name.starts_with("fd") {
        StorageTransport::Floppy
    } else if name.starts_with("sr") {
        StorageTransport::Optical
    } else if std::fs::read_to_string(class_path.join("device/type")).ok().and_then(|v| v.trim().parse::<u8>().ok()) == Some(5) {
        StorageTransport::Optical
    } else {
        transport
    };
    let removable_value = std::fs::read_to_string(class_path.join("removable"))
        .ok()
        .or_else(|| real_path.parent().and_then(|parent| {
            std::fs::read_to_string(parent.join("removable")).ok()
        }));
    let removable = removable_value
        .and_then(|value| match value.trim() { "0" => Some(false), "1" => Some(true), _ => None });
    let sectors = std::fs::read_to_string(class_path.join("size")).ok()
        .and_then(|value| value.trim().parse::<u64>().ok());
    let capacity = sectors.and_then(|value| value.checked_mul(512));
    let rotational = std::fs::read_to_string(class_path.join("queue/rotational")).ok()
        .and_then(|value| match value.trim() { "0" => Some(false), "1" => Some(true), _ => None });
    (transport, capacity, rotational, removable)
}

#[cfg(target_os = "linux")]
pub fn storage_snapshot_for(path: impl AsRef<std::path::Path>) -> StorageSnapshot {
    use crate::hardware::{StorageSnapshot, StorageTransport};
    let path = path.as_ref();
    let Some((device, fs_type, read_only)) = linux_mount_for(path) else {
        return StorageSnapshot::unknown();
    };
    if matches!(fs_type.as_str(), "overlay" | "tmpfs" | "ramfs" | "proc" | "sysfs" | "nfs" | "nfs4" | "cifs" | "fuse" | "fuseblk") {
        return StorageSnapshot {
            transport: if matches!(fs_type.as_str(), "nfs" | "nfs4" | "cifs") {
                StorageTransport::Network
            } else if matches!(fs_type.as_str(), "tmpfs" | "ramfs") {
                StorageTransport::RamDisk
            } else { StorageTransport::Unknown },
            capacity_bytes: None, read_only: Some(read_only), removable: None,
            average_read_latency_us: None, sequential_read_bytes_per_sec: None, rotational: None,
        };
    }
    let (transport, capacity_bytes, rotational, removable) = linux_block_metadata(&device);
    StorageSnapshot {
        transport, capacity_bytes, read_only: Some(read_only), removable,
        average_read_latency_us: None, sequential_read_bytes_per_sec: None, rotational,
    }
}

#[cfg(target_os = "linux")]
pub fn storage_snapshot() -> StorageSnapshot {
    let Ok(path) = std::env::current_dir() else { return StorageSnapshot::unknown(); };
    storage_snapshot_for(path)
}

#[cfg(not(target_os = "linux"))]
pub fn storage_snapshot_for(_path: impl AsRef<std::path::Path>) -> StorageSnapshot {
    StorageSnapshot::unknown()
}

#[cfg(not(target_os = "linux"))]
pub fn storage_snapshot() -> StorageSnapshot { StorageSnapshot::unknown() }

/// Seek-based host file adapter for the no_std ReadAt contract.
/// Caller-owned buffers are used; no read-ahead or heap cache is added.
pub struct FileReadAt { file: std::fs::File }

impl FileReadAt {
    pub fn open(path: impl AsRef<std::path::Path>) -> std::io::Result<Self> {
        Ok(Self { file: std::fs::File::open(path)? })
    }
    pub fn len(&self) -> std::io::Result<u64> { Ok(self.file.metadata()?.len()) }
}

impl crate::hardware::ReadAt for FileReadAt {
    fn read_at(&mut self, offset: u64, output: &mut [u8]) -> Result<usize, crate::hardware::StorageError> {
        #[cfg(unix)]
        {
            use std::os::unix::fs::FileExt;
            self.file.read_at(output, offset)
                .map_err(|_| crate::hardware::StorageError::Backend)
        }
        #[cfg(windows)]
        {
            use std::os::windows::fs::FileExt;
            self.file.seek_read(output, offset)
                .map_err(|_| crate::hardware::StorageError::Backend)
        }
        #[cfg(not(any(unix, windows)))]
        {
            use std::io::{Read, Seek, SeekFrom};
            self.file.seek(SeekFrom::Start(offset))
                .map_err(|_| crate::hardware::StorageError::Backend)?;
            self.file.read(output)
                .map_err(|_| crate::hardware::StorageError::Backend)
        }
    }
}

#[cfg(all(test, target_os = "linux"))]
mod storage_probe_tests {
    #[test]
    fn mount_field_escape_sequences_are_decoded() {
        assert_eq!(super::unescape_mount_field("/media/My\\040Disk"), "/media/My Disk");
        assert_eq!(super::unescape_mount_field("/a\\134b"), "/a\\b");
    }
}

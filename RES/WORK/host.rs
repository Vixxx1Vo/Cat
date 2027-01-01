//! Standard-library host probes for the desktop frontend.
//! Unsupported fields remain Unknown; this module never reads SPD or issues
//! raw controller commands.

use crate::hardware::{EccState, MemoryKind, MemoryPressure, MemorySnapshot, StorageSnapshot};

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
fn linux_block_metadata(device: &str) -> (crate::hardware::StorageTransport, Option<u64>, Option<bool>) {
    use crate::hardware::StorageTransport;
    let link = std::path::Path::new("/sys/dev/block").join(device);
    let Ok(real_path) = std::fs::canonicalize(link) else {
        return (StorageTransport::Unknown, None, None);
    };
    let path_text = real_path.to_string_lossy().to_ascii_lowercase();
    let transport = if path_text.contains("nvme") {
        StorageTransport::NvmePcie
    } else if path_text.contains("/ata") || path_text.contains("sata") {
        StorageTransport::Sata
    } else if path_text.contains("/ide") {
        StorageTransport::Pata
    } else if path_text.contains("/usb") {
        StorageTransport::UsbMassStorage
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
        return (transport, None, None);
    };
    let class_path = std::path::Path::new("/sys/class/block").join(name);
    let sectors = std::fs::read_to_string(class_path.join("size")).ok()
        .and_then(|value| value.trim().parse::<u64>().ok());
    let capacity = sectors.and_then(|value| value.checked_mul(512));
    let rotational = std::fs::read_to_string(class_path.join("queue/rotational")).ok()
        .and_then(|value| match value.trim() { "0" => Some(false), "1" => Some(true), _ => None });
    (transport, capacity, rotational)
}

#[cfg(target_os = "linux")]
pub fn storage_snapshot() -> StorageSnapshot {
    use crate::hardware::{StorageSnapshot, StorageTransport};
    let Ok(path) = std::env::current_dir() else { return StorageSnapshot::unknown(); };
    let Some((device, fs_type, read_only)) = linux_mount_for(&path) else {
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
    let (transport, capacity_bytes, rotational) = linux_block_metadata(&device);
    let removable = std::fs::read_to_string(std::path::Path::new("/sys/class/block").join(std::fs::canonicalize(std::path::Path::new("/sys/dev/block").join(&device)).ok().and_then(|path| path.file_name().map(|name| name.to_os_string())).unwrap_or_default()).join("removable"))
        .ok().and_then(|value| match value.trim() { "0" => Some(false), "1" => Some(true), _ => None });
    StorageSnapshot {
        transport, capacity_bytes, read_only: Some(read_only), removable,
        average_read_latency_us: None, sequential_read_bytes_per_sec: None, rotational,
    }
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
        use std::io::{Read, Seek, SeekFrom};
        self.file.seek(SeekFrom::Start(offset)).map_err(|_| crate::hardware::StorageError::Backend)?;
        self.file.read(output).map_err(|_| crate::hardware::StorageError::Backend)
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

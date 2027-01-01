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

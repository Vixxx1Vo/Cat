//! Desktop terminal frontend for the portable Cat animation core.
//!
//! This layer intentionally uses `std` and `crossterm`; it is not the
//! constrained `no_std` runtime. It owns terminal setup, keyboard polling,
//! frame pacing and restoration of terminal state.

use cat::Animation;
use crossterm::{
    cursor::{Hide, MoveTo, Show},
    event::{self, Event, KeyCode},
    execute, queue,
    style::Print,
    terminal::{self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen},
};
use std::{
    env,
    fs::{self, OpenOptions},
    io::{self, Write},
    thread,
    time::{Duration, Instant},
};

const RUN_MARKER: &str = ".cat-running";

fn append_crush_log(message: &str) {
    if let Ok(mut file) = OpenOptions::new()
        .create(true)
        .append(true)
        .open("CRUSH.log")
    {
        let _ = writeln!(file, "{message}");
    }
}

fn install_crash_logging() {
    if std::path::Path::new(RUN_MARKER).exists() {
        append_crush_log("Previous Cat session ended unexpectedly.");
    }
    let _ = fs::write(RUN_MARKER, b"running\n");
    append_crush_log("Session started.");
    std::panic::set_hook(Box::new(|info| {
        append_crush_log(&format!("PANIC: {info}"));
    }));
}

struct RunMarker;
impl Drop for RunMarker {
    fn drop(&mut self) {
        let _ = fs::remove_file(RUN_MARKER);
    }
}

fn print_hardware_report() {
    let memory = cat::host::memory_snapshot();
    let storage = cat::host::storage_snapshot();
    let modules = cat::host::memory_modules();
    let inventory = cat::hardware::MemoryInventory { modules: &modules };
    let plan = cat::hardware::plan_runtime(memory, storage);
    println!("CAT hardware report");
    println!("RAM class: {:?}", memory.kind);
    println!("RAM total: {}", memory.total_bytes.map(|v| format!("{} bytes", v)).unwrap_or_else(|| "UNKNOWN".to_string()));
    println!("RAM available: {}", memory.available_bytes.map(|v| format!("{} bytes", v)).unwrap_or_else(|| "UNKNOWN".to_string()));
    println!("Memory pressure: {:?}", memory.pressure);
    println!("ECC telemetry: {:?}", memory.ecc);
    println!("SMBIOS/DMI memory modules: {}", inventory.module_count());
    for (index, module) in modules.iter().enumerate() {
        println!(
            "  Module {}: {:?}, {:?}, {}",
            index + 1,
            module.technology,
            module.form_factor,
            module.capacity_bytes
                .map(|value| format!("{} bytes", value))
                .unwrap_or_else(|| "capacity UNKNOWN".to_string())
        );
    }
    println!("Module ECC/current health remains UNKNOWN unless separately exposed.");
    println!("Storage transport: {:?}", storage.transport);
    println!(
        "Storage capacity: {}",
        storage.capacity_bytes
            .map(|value| format!("{} bytes", value))
            .unwrap_or_else(|| "UNKNOWN".to_string())
    );
    println!("Storage removable: {:?}", storage.removable);
    println!("Storage rotational: {:?}", storage.rotational);
    println!("Storage read latency: {:?}", storage.average_read_latency_us);
    println!("Storage sequential throughput: {:?}", storage.sequential_read_bytes_per_sec);
    println!("Adaptive Cat budget: {} bytes", plan.cat_owned_budget_bytes);
    println!("Row / I-O buffers: {} / {} bytes", plan.row_buffer_bytes, plan.io_buffer_bytes);
    println!("Frame cache / prefetch: {} / {} frames", plan.frame_cache_frames, plan.prefetch_frames);
    println!("UNKNOWN means no trustworthy platform telemetry is implemented.");
}

/// 100 ms per frame gives the current 10 FPS playback rate.
const FRAME_DELAY: Duration = Duration::from_millis(100);

/// Restores raw mode and terminal presentation when the scope exits.
struct TerminalGuard;

impl TerminalGuard {
    fn enter() -> io::Result<Self> {
        terminal::enable_raw_mode()?;
        let mut out = io::stdout();
        if let Err(error) = execute!(out, EnterAlternateScreen, Hide, Clear(ClearType::All)) {
            let _ = terminal::disable_raw_mode();
            return Err(error);
        }
        Ok(Self)
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let mut out = io::stdout();
        let _ = execute!(out, Show, LeaveAlternateScreen, Clear(ClearType::All));
        let _ = terminal::disable_raw_mode();
    }
}

#[derive(Clone, Copy)]
enum CatMode {
    Main,
    Mini,
    Quit,
}

/// Selects a mode from a command-line argument or the startup menu.
fn choose_mode() -> io::Result<CatMode> {
    let arg = env::args().nth(1);
    match arg.as_deref() {
        Some("--main") => return Ok(CatMode::Main),
        Some("--mini") => return Ok(CatMode::Mini),
        _ => {}
    }

    println!("🐈 CAT — choose animation mode");
    println!("0) Main cat");
    println!("1) Mini cat / widgets (10x20)");
    println!("Q) Quit");
    println!();
    println!("Cat 3D");
    print!("Your choice: ");
    io::stdout().flush()?;

    let mut choice = String::new();
    io::stdin().read_line(&mut choice)?;
    match choice.trim().to_ascii_lowercase().as_str() {
        "0" | "main" => Ok(CatMode::Main),
        "1" | "mini" => Ok(CatMode::Mini),
        "q" | "quit" => Ok(CatMode::Quit),
        _ => Ok(CatMode::Main),
    }
}

/// Validates an external CAT1 resource using a fixed 256-byte I/O cache
/// and a 288-byte frame directory. No whole-file allocation is performed.
fn check_cat1(path: &str) -> io::Result<()> {
    let mut reader = cat::host::FileReadAt::open(path)?;
    let file_len = reader.len()?;
    let storage = cat::host::storage_snapshot_for(path);
    let memory = cat::host::memory_snapshot();
    let plan = cat::hardware::plan_runtime(memory, storage);
    let mut cache_storage = [0u8; 256];
    let cache_len = usize::from(plan.io_buffer_bytes).clamp(1, cache_storage.len());
    let cache = &mut cache_storage[..cache_len];
    let index = cat::hardware::PackedFileIndex::build(&mut reader, file_len, cache)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, format!("CAT1 validation failed: {error:?}")))?;
    let mut row = [0u8; 255];
    let mut decoded_rows = 0usize;

    for frame in 0..cat::hardware::MAX_INDEXED_FRAMES {
        let height = index.frame_height(&mut reader, cache, frame)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, format!("CAT1 frame header failed: {error:?}")))?;
        if height > 0 {
            index.decode_row(&mut reader, cache, frame, 0, &mut row)
                .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, format!("CAT1 row decode failed: {error:?}")))?;
            decoded_rows += 1;
        }
    }

    println!("CAT1 resource: {path}");
    println!("Backing storage transport: {:?}", storage.transport);
    println!("Backing storage capacity: {:?}", storage.capacity_bytes);
    println!("Backing storage rotational: {:?}", storage.rotational);
    println!("Adaptive Cat memory budget: {} bytes", plan.cat_owned_budget_bytes);
    println!("Adaptive storage I/O cache: {} bytes", cache_len);
    println!("File size: {file_len} bytes");
    println!("Validated frames: {}", cat::hardware::MAX_INDEXED_FRAMES);
    println!("Random-access row probes: {decoded_rows}");
    println!(
        "Working buffers: {}-byte I/O cache + 255-byte row + 288-byte index",
        cache_len
    );
    Ok(())
}

/// Runs the terminal frontend: choose resource, validate, draw and poll keys.
fn main() -> io::Result<()> {
    install_crash_logging();
    if env::args().nth(1).as_deref() == Some("--check-cat1") {
        let path = env::args().nth(2).ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidInput, "usage: cat --check-cat1 PATH")
        })?;
        check_cat1(&path)?;
        return Ok(());
    }
    if env::args().any(|arg| arg == "--hardware-report") {
        print_hardware_report();
        return Ok(());
    }
    let _run_marker = RunMarker;
    match run() {
        Ok(()) => Ok(()),
        Err(error) => {
            append_crush_log(&format!("IO_ERROR: {error}"));
            let columns = terminal::size().map(|(width, _)| width).unwrap_or(0);
            if columns < 50 {
                eprintln!("CAT ERROR: see CRUSH.log");
            } else {
                eprintln!("CAT ERROR: {error}");
            }
            Ok(())
        }
    }
}

fn run() -> io::Result<()> {
    let mode = choose_mode()?;
    if matches!(mode, CatMode::Quit) {
        return Ok(());
    }
    let animation = match mode {
        CatMode::Main => Animation::main_cat(),
        CatMode::Mini => Animation::mini_cat(),
        CatMode::Quit => unreachable!(),
    };
    let frame_count = animation.frame_count();

    if !animation.is_valid() {
        append_crush_log(&format!("ERR_FRAME_COUNT: expected 72, found {frame_count}"));
        let columns = terminal::size().map(|(w, _)| w).unwrap_or(0);
        if columns < 50 {
            eprintln!("ERR_FRAME_COUNT: invalid animation");
        } else {
            eprintln!("ERR_FRAME_COUNT: expected 72 frames, found {frame_count}. Check RES/TEXT resources.");
        }
        return Ok(());
    }

    let _guard = TerminalGuard::enter()?;
    let mut stdout = io::stdout();
    let mut frame_index = 0usize;

    loop {
        let frame_start = Instant::now();

        if event::poll(Duration::from_millis(1))? {
            if let Event::Key(key) = event::read()? {
                if matches!(
                    key.code,
                    KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('Q')
                ) {
                    break;
                }
            }
        }

        let frame = animation.frame_at(frame_index).expect("frame index is in range");
        let (columns, rows) = terminal::size().unwrap_or((80, 24));
        let clipped = frame
            .lines()
            .take(rows.saturating_sub(2) as usize)
            .map(|line| line.chars().take(columns as usize).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n");
        let visible_height = clipped.lines().count() as u16;
        queue!(stdout, MoveTo(0, 0), Clear(ClearType::All), Print(clipped))?;
        let status = if columns < 50 {
            match mode {
                CatMode::Main => "MAIN Q:quit",
                CatMode::Mini => "MINI Q:quit",
                CatMode::Quit => unreachable!(),
            }
        } else {
            match mode {
                CatMode::Main => "Main cat  |  10 FPS  |  Q / Esc: quit",
                CatMode::Mini => "Mini cat  |  10 FPS  |  Q / Esc: quit",
                CatMode::Quit => unreachable!(),
            }
        };
        queue!(stdout, MoveTo(0, visible_height + 1), Print(status))?;
        stdout.flush()?;

        frame_index = (frame_index + 1) % frame_count;
        let elapsed = frame_start.elapsed();
        if elapsed < FRAME_DELAY {
            thread::sleep(FRAME_DELAY - elapsed);
        }
    }

    Ok(())
}

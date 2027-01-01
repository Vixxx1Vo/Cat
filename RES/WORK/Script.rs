//! Desktop terminal frontend for the portable Cat animation core.\n//!\n//! This layer intentionally uses `std` and `crossterm`; it is not the\n//! constrained `no_std` runtime. It owns terminal setup, keyboard polling,\n//! frame pacing and restoration of terminal state.\n\nuse cat::Animation;
use crossterm::{
    cursor::{Hide, MoveTo, Show},
    event::{self, Event, KeyCode},
    execute, queue,
    style::Print,
    terminal::{self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen},
};
use std::{
    env,
    io::{self, Write},
    thread,
    time::{Duration, Instant},
};

/// 100 ms per frame gives the current 10 FPS playback rate.\nconst FRAME_DELAY: Duration = Duration::from_millis(100);

/// Restores raw mode and terminal presentation when the scope exits.\nstruct TerminalGuard;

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

/// Selects a mode from a command-line argument or the startup menu.\nfn choose_mode() -> io::Result<CatMode> {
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

/// Runs the terminal frontend: choose resource, validate, draw and poll keys.\nfn main() -> io::Result<()> {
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
        eprintln!("Expected 72 frames, found {frame_count}.");
        return Ok(());
    }

    let _guard = TerminalGuard::enter()?;
    let mut stdout = io::stdout();
    let mut frame_index = 0usize;

    loop {
        let frame_start = Instant::now();

        if event::poll(Duration::from_millis(1))? {
            if let Event::Key(key) = event::read()? {
                if matches!(key.code, KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('Q')) {
                    break;
                }
            }
        }

        let frame = animation.frame_at(frame_index).expect("frame index is in range");
        queue!(stdout, MoveTo(0, 0), Clear(ClearType::All), Print(frame))?;
        let height = frame.lines().count() as u16;
        queue!(
            stdout,
            MoveTo(0, height + 1),
            Print(match mode {
                CatMode::Main => "Main cat  |  10 FPS  |  Q / Esc: quit",
                CatMode::Mini => "Mini cat  |  10 FPS  |  Q / Esc: quit",
                CatMode::Quit => unreachable!(),
            })
        )?;
        stdout.flush()?;

        frame_index = (frame_index + 1) % frame_count;
        let elapsed = frame_start.elapsed();
        if elapsed < FRAME_DELAY {
            thread::sleep(FRAME_DELAY - elapsed);
        }
    }

    Ok(())
}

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

const FRAME_DELAY: Duration = Duration::from_millis(100);
const FRAME_SEPARATOR: &str = "\n---FRAME---\n";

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

fn choose_mode() -> io::Result<CatMode> {
    let arg = env::args().nth(1);
    match arg.as_deref() {
        Some("--main") => return Ok(CatMode::Main),
        Some("--mini") => return Ok(CatMode::Mini),
        _ => {}
    }

    println!("🐈 CAT — choose animation mode");
    println!("1) Main cat");
    println!("0) Mini cat / widgets (10x20)");
    println!("Q) Quit");
    println!();
    println!("+-------------+");
    println!("|             |");
    println!("|   Cat 3D    |");
    println!("|             |");
    println!("+-------------+");
    print!("Your choice: ");
    io::stdout().flush()?;

    let mut choice = String::new();
    io::stdin().read_line(&mut choice)?;
    match choice.trim().to_ascii_lowercase().as_str() {
        "1" | "main" => Ok(CatMode::Main),
        "0" | "mini" => Ok(CatMode::Mini),
        "q" | "quit" => Ok(CatMode::Quit),
        _ => Ok(CatMode::Main),
    }
}

fn main() -> io::Result<()> {
    let mode = choose_mode()?;
    if matches!(mode, CatMode::Quit) {
        return Ok(());
    }
    let animation = match mode {
        CatMode::Main => include_str!("3Dc.txt"),
        CatMode::Mini => include_str!("3Dc2.txt"),
        CatMode::Quit => unreachable!(),
    };
    let frames: Vec<&str> = animation.trim_end_matches('\n').split(FRAME_SEPARATOR).collect();

    if frames.len() != 72 {
        eprintln!("Expected 72 frames, found {}.", frames.len());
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

        queue!(stdout, MoveTo(0, 0), Clear(ClearType::All), Print(frames[frame_index]))?;
        let height = frames[frame_index].lines().count() as u16;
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

        frame_index = (frame_index + 1) % frames.len();
        let elapsed = frame_start.elapsed();
        if elapsed < FRAME_DELAY {
            thread::sleep(FRAME_DELAY - elapsed);
        }
    }

    Ok(())
}

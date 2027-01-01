#![no_main]
#![no_std]

use core::fmt::Write;
use core::time::Duration;
use uefi::prelude::*;
use uefi::system;

const MAIN_FRAMES: &str = include_str!("../../TEXT/3Df.txt");

#[entry]
fn main() -> Status {
    uefi::helpers::init().unwrap();

    for frame in MAIN_FRAMES
        .split("---FRAME---")
        .filter(|frame| !frame.trim().is_empty())
    {
        system::with_stdout(|stdout| {
            let _ = stdout.clear();
            let _ = stdout.write_str(frame);
        });
        uefi::boot::stall(Duration::from_millis(100));
    }

    system::with_stdout(|stdout| {
        let _ = stdout.clear();
        let _ = writeln!(stdout, "CAT / UEFI application finished.");
        let _ = writeln!(stdout, "Returning control to the UEFI boot manager.");
    });

    Status::SUCCESS
}

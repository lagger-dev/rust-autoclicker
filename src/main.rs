use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use clap::{Parser, ValueEnum};
use enigo::{Button, Direction, Enigo, Mouse, Settings};
use rdev::{listen, Event, EventType};

#[derive(Clone, Copy, ValueEnum)]
enum ClickButton {
    Left,
    Right,
    Middle,
}

impl ClickButton {
    fn enigo_button(self) -> Button {
        match self {
            Self::Left => Button::Left,
            Self::Right => Button::Right,
            Self::Middle => Button::Middle,
        }
    }
}

#[derive(Parser)]
#[command(name = "rust-autoclicker")]
#[command(about = "A simple cross-platform mouse click utility")]
struct Args {
    #[arg(short, long, default_value_t = 100)]
    interval: u64,

    #[arg(short, long, value_enum, default_value_t = ClickButton::Left)]
    button: ClickButton,

    #[arg(short, long)]
    count: Option<u64>,
}

fn main() {
    let args = Args::parse();

    if args.interval < 10 {
        eprintln!("Interval must be at least 10 ms.");
        std::process::exit(2);
    }

    println!("rust-autoclicker");
    println!("F8: start / stop");
    println!("Esc: exit");
    println!("Interval: {} ms", args.interval);

    let running = Arc::new(AtomicBool::new(false));
    let stop = Arc::new(AtomicBool::new(false));

    let click_running = Arc::clone(&running);
    let click_stop = Arc::clone(&stop);
    let click_thread = thread::spawn(move || {
        let mut enigo = Enigo::new(&Settings::default()).expect("Failed to initialize mouse control");
        let mut completed = 0_u64;
        let delay = Duration::from_millis(args.interval);

        loop {
            if click_stop.load(Ordering::SeqCst) {
                break;
            }

            if !click_running.load(Ordering::SeqCst) {
                thread::sleep(Duration::from_millis(10));
                continue;
            }

            let started = Instant::now();
            enigo.button(args.button.enigo_button(), Direction::Click).ok();
            completed += 1;

            if let Some(limit) = args.count {
                if completed >= limit {
                    click_running.store(false, Ordering::SeqCst);
                    println!("Completed {} clicks.", completed);
                    completed = 0;
                }
            }

            let elapsed = started.elapsed();
            if elapsed < delay {
                thread::sleep(delay - elapsed);
            }
        }
    });

    let hotkey_running = Arc::clone(&running);
    let hotkey_stop = Arc::clone(&stop);

    if let Err(error) = listen(move |event: Event| {
        if event.event_type != EventType::KeyPress {
            return;
        }

        match event.name.as_deref() {
            Some("F8") => {
                let active = hotkey_running.fetch_xor(true, Ordering::SeqCst);
                if active {
                    println!("Stopping.");
                } else {
                    println!("Running.");
                }
            }
            _ if event.name.as_deref() == Some("Esc") => {
                hotkey_stop.store(true, Ordering::SeqCst);
                hotkey_running.store(false, Ordering::SeqCst);
                println!("Exiting.");
                std::process::exit(0);
            }
            _ => {}
        }

    }) {
        eprintln!("Global keyboard listener failed: {error}");
        hotkey_stop.store(true, Ordering::SeqCst);
    }

    let _ = click_thread.join();
}

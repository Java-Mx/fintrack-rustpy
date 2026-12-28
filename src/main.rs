mod app;
mod db;
mod finance;
mod keybindings;
mod models;
mod ui;
mod updater;

use std::{io, panic};

use crossterm::{
    event::{
        self, DisableMouseCapture, EnableMouseCapture, Event, KeyEventKind,
        KeyboardEnhancementFlags, PopKeyboardEnhancementFlags, PushKeyboardEnhancementFlags,
    },
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, backend::CrosstermBackend};

use crate::{app::App, db::Database, ui::draw};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "--version" | "-V" => {
                println!("FinTrack-Rustpy v{}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            "--print-data-dir" => {
                println!("{}", Database::default_data_dir()?.display());
                return Ok(());
            }
            "--check-updates" => {
                match updater::check_github_updates_blocking() {
                    Ok(updater::UpdateCheckOutcome::UpdateAvailable { release }) => {
                        println!(
                            "UPDATE_AVAILABLE: current=v{} latest=v{} tag={} asset={}",
                            updater::CURRENT_VERSION,
                            release.version,
                            release.tag_name,
                            release
                                .asset
                                .as_ref()
                                .map(|a| a.name.as_str())
                                .unwrap_or("none")
                        );
                    }
                    Ok(updater::UpdateCheckOutcome::UpToDate { latest }) => {
                        println!(
                            "UP_TO_DATE: current=v{} latest=v{} tag={}",
                            updater::CURRENT_VERSION,
                            latest.version,
                            latest.tag_name
                        );
                    }
                    Ok(updater::UpdateCheckOutcome::NoStableRelease) => {
                        println!("NO_STABLE_RELEASE: current=v{}", updater::CURRENT_VERSION);
                    }
                    Err(err) => {
                        eprintln!(
                            "UPDATE_CHECK_ERROR [{}]: {}",
                            err.kind.short_label(),
                            err.display_message()
                        );
                        std::process::exit(1);
                    }
                }
                return Ok(());
            }
            "--help" | "-h" => {
                println!(
                    "FinTrack-Rustpy v{}\nOffline-first personal finance manager for the terminal\n\nUSAGE:\n  Fintrack.exe [OPTIONS]\n\nOPTIONS:\n  -V, --version         Print version information and exit\n  --print-data-dir      Print active database directory and exit\n  --check-updates       Check GitHub Releases over HTTPS and exit\n  -h, --help            Print help information and exit\n\nENVIRONMENT:\n  FINTRACK_DATA_DIR     Optional override directory for finance.sqlite3",
                    env!("CARGO_PKG_VERSION")
                );
                return Ok(());
            }
            _ => {}
        }
    }

    let mut database = Database::open_default()?;
    let mut app = App::new(&database)?;
    app.start_background_update_check();

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    // Best-effort keyboard enhancement for KeyEventKind::Release on supported terminals
    let enhanced_keys = execute!(
        stdout,
        PushKeyboardEnhancementFlags(KeyboardEnhancementFlags::REPORT_EVENT_TYPES)
    )
    .is_ok();
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let original_hook = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        let _ = disable_raw_mode();
        if enhanced_keys {
            let _ = execute!(io::stdout(), PopKeyboardEnhancementFlags);
        }
        let _ = execute!(io::stdout(), DisableMouseCapture, LeaveAlternateScreen);
        original_hook(info);
    }));

    let result = run(&mut terminal, &mut app, &mut database);

    disable_raw_mode()?;
    if enhanced_keys {
        let _ = execute!(terminal.backend_mut(), PopKeyboardEnhancementFlags);
    }
    execute!(
        terminal.backend_mut(),
        DisableMouseCapture,
        LeaveAlternateScreen
    )?;
    terminal.show_cursor()?;
    result?;
    Ok(())
}

fn run(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: &mut App,
    database: &mut Database,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut redraw = true;
    let mut next_clock_tick = std::time::Instant::now() + std::time::Duration::from_secs(1);
    loop {
        if app.poll_updater() {
            redraw = true;
        }
        if app.should_quit_for_update {
            break;
        }
        if redraw {
            app.refresh_clock();
            terminal.draw(|frame| draw(frame, app))?;
            redraw = false;
        }
        let max_poll = if app.updater.is_busy() {
            std::time::Duration::from_millis(120)
        } else {
            next_clock_tick.saturating_duration_since(std::time::Instant::now())
        };
        if event::poll(max_poll)? {
            match event::read()? {
                Event::Key(key) => {
                    if matches!(
                        key.kind,
                        KeyEventKind::Press | KeyEventKind::Release | KeyEventKind::Repeat
                    ) {
                        if app.handle_key_event(key, database)? {
                            break;
                        }
                        redraw = true;
                    }
                }
                Event::Mouse(mouse) => {
                    let old_hover = app.hovered_hitbox;
                    if app.handle_mouse(mouse, database)? {
                        break;
                    }
                    redraw |= old_hover != app.hovered_hitbox
                        || !matches!(mouse.kind, crossterm::event::MouseEventKind::Moved);
                }
                Event::Resize(_, _) => {
                    terminal.autoresize()?;
                    redraw = true;
                }
                _ => {}
            }
        }
        if std::time::Instant::now() >= next_clock_tick {
            let previous_time = app.format_time();
            app.refresh_clock();
            if app.format_time() != previous_time {
                redraw = true;
            }
            next_clock_tick = std::time::Instant::now() + std::time::Duration::from_secs(1);
        }
    }
    Ok(())
}

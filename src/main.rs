//! Binary entrypoint for the Feather lightweight multi-window desktop browser.

mod browser;
mod platform;

use browser::BrowserManager;
use feather::settings::Settings;
use platform::UserEvent;
use tao::event::{Event, KeyEvent, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tracing::Level;

fn version_string() -> String {
    format!(
        "{} {} (target: {}, platform: {}/{})",
        env!("CARGO_PKG_NAME"),
        env!("CARGO_PKG_VERSION"),
        env!("FEATHER_BUILD_TARGET"),
        std::env::consts::OS,
        std::env::consts::ARCH
    )
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|arg| arg == "--version" || arg == "-V") {
        println!("{}", version_string());
        return Ok(());
    }
    let start_incognito = args.iter().any(|arg| arg == "--private" || arg == "--incognito");
    let initial_url = args
        .iter()
        .find(|arg| !arg.starts_with('-'))
        .map(String::as_str);

    let filter = std::env::var("RUST_LOG").unwrap_or_else(|_| "info".to_string());
    let max_level = match filter.to_ascii_lowercase().as_str() {
        "trace" => Level::TRACE,
        "debug" => Level::DEBUG,
        "warn" => Level::WARN,
        "error" => Level::ERROR,
        _ => Level::INFO,
    };
    tracing_subscriber::fmt().with_max_level(max_level).init();

    tracing::info!("Starting Feather");

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();
    let loaded_settings = Settings::load_default();

    let mut manager = BrowserManager::new(proxy, loaded_settings);
    manager.create_window(&event_loop, start_incognito, initial_url)?;

    let mut modifiers = tao::keyboard::ModifiersState::default();

    event_loop.run(move |event, target, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent {
                window_id,
                event: WindowEvent::CloseRequested,
                ..
            } => {
                manager.windows.remove(&window_id);
                if manager.windows.is_empty() {
                    tracing::info!("All windows closed; exiting cleanly");
                    *control_flow = ControlFlow::Exit;
                }
            }
            Event::WindowEvent {
                window_id,
                event: WindowEvent::Resized(_),
                ..
            } => manager.resize_window_tabs(window_id),
            Event::WindowEvent {
                event: WindowEvent::ModifiersChanged(new_mods),
                ..
            } => {
                modifiers = new_mods;
            }
            Event::WindowEvent {
                window_id,
                event:
                    WindowEvent::KeyboardInput {
                        event:
                            KeyEvent {
                                physical_key,
                                state: tao::event::ElementState::Pressed,
                                ..
                            },
                        ..
                    },
                ..
            } => manager.handle_key(window_id, physical_key, modifiers, target, control_flow),
            Event::UserEvent(user_event) => {
                manager.handle_user_event(user_event, target, control_flow);
            }
            _ => {}
        }
    });
}

//! The desktop preview of the phone app. It has no Bluetooth or GPS, so it always plays the demo ride.

#[cfg(not(target_os = "android"))]
fn main() -> eframe::Result {
    use eframe::egui;
    use pillion::engine::{Appearance, Engine};
    use pillion::ui::CompanionApp;
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};

    const PHONE_SIZE: [f32; 2] = [412.0, 892.0];
    const TICK: Duration = Duration::from_millis(50);

    let mut args = std::env::args().skip(1);
    let mut screenshot = None;
    let mut tab = None;
    let mut appearance = None;
    let mut language = None;
    let mut width = PHONE_SIZE[0];
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--screenshot" => screenshot = args.next(),
            "--tab" => tab = args.next(),
            "--appearance" => appearance = args.next(),
            // To check every language fits, and on narrow phones (360 points is common).
            "--language" => language = args.next(),
            "--width" => width = args.next().and_then(|w| w.parse().ok()).unwrap_or(width),
            _ => {}
        }
    }

    // A Wayland window that's covered by others is never asked to draw, which would stall the
    // screenshot. X11 draws regardless, so use it for screenshots when it's there.
    if screenshot.is_some() && std::env::var_os("DISPLAY").is_some() {
        std::env::remove_var("WAYLAND_DISPLAY");
    }

    let engine = Arc::new(Mutex::new(Engine::new()));
    if let Ok(mut e) = engine.lock() {
        e.start_demo();
        // A few made-up past rides, so the Rides list has something to show in the preview.
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
        e.settings.rides = vec![
            pillion::application::engine::PastRide { ended_unix: now - 3_600, km: 6.4, kwh: 0.21, minutes: 17 },
            pillion::application::engine::PastRide { ended_unix: now - 90_000, km: 12.8, kwh: 0.44, minutes: 31 },
            pillion::application::engine::PastRide { ended_unix: now - 260_000, km: 3.1, kwh: 0.09, minutes: 9 },
        ];
        match appearance.as_deref() {
            Some("light") => e.settings.appearance = Appearance::Light,
            Some("dark") => e.settings.appearance = Appearance::Dark,
            _ => {}
        }
        match language.as_deref() {
            Some("en") => e.settings.language = Some(pillion::locale::Lang::En),
            Some("it") => e.settings.language = Some(pillion::locale::Lang::It),
            Some("ru") => e.settings.language = Some(pillion::locale::Lang::Ru),
            _ => {}
        }
    }
    let ticking = Arc::clone(&engine);
    std::thread::spawn(move || {
        let start = Instant::now();
        loop {
            if let Ok(mut e) = ticking.lock() {
                e.tick(start.elapsed().as_secs_f64());
            }
            std::thread::sleep(TICK);
        }
    });

    // A window behind others gets no refresh signal, and waiting for one would stall the screenshot.
    let wait_for_refresh = screenshot.is_none();
    let options = eframe::NativeOptions {
        glow_options: eframe::egui_glow::GlowConfiguration { vsync: wait_for_refresh, ..Default::default() },
        viewport: egui::ViewportBuilder::default()
            .with_title("Pillion (preview)")
            .with_inner_size([width, PHONE_SIZE[1]])
            .with_resizable(false),
        ..Default::default()
    };
    eframe::run_native(
        "Pillion",
        options,
        Box::new(move |_cc| {
            let mut app = CompanionApp::new(engine, screenshot);
            if let Some(tab) = &tab {
                app.open_tab(tab);
            }
            Ok(Box::new(app))
        }),
    )
}

#[cfg(target_os = "android")]
fn main() {}

#![windows_subsystem = "windows"]

mod generator;
mod tray;
mod windows_api;

use std::{
    env,
    path::{Path, PathBuf},
    sync::mpsc,
    thread,
    time::Duration,
};
use tray_icon::menu::MenuEvent;
use winit::event_loop::{ControlFlow, EventLoop};

fn main() {
    let base_dir = env::current_exe()
        .unwrap_or_else(|_| PathBuf::from("."))
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .to_path_buf();

    let output_path = base_dir.join("printstream.png");
    let ico_path = base_dir.join("icon.ico");

    let icon = tray::prepare_icons(&ico_path);
    let (_tray_icon, next_id, quit_id) = tray::build_tray(icon);

    let (tx, rx) = mpsc::channel::<()>();

    thread::spawn(move || loop {
        generator::generate_wallpaper(&output_path, &ico_path);
        let _ = rx.recv_timeout(Duration::from_secs(15 * 60));
    });

    let event_loop = EventLoop::new().unwrap();
    event_loop.set_control_flow(ControlFlow::Wait);

    #[allow(deprecated)]
    event_loop
        .run(move |_event, elwt| {
            while let Ok(menu_event) = MenuEvent::receiver().try_recv() {
                if menu_event.id == next_id {
                    let _ = tx.send(());
                } else if menu_event.id == quit_id {
                    elwt.exit();
                }
            }
        })
        .unwrap();
}

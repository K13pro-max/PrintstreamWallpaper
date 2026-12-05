use std::{ffi::OsStr, os::windows::ffi::OsStrExt, path::Path};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    SystemParametersInfoW, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE, SPI_SETDESKWALLPAPER,
};
use winrt_notification::{Duration as ToastDuration, IconCrop, Sound, Toast};

pub fn set_wallpaper(path: &Path) {
    let wide_path: Vec<u16> = OsStr::new(path)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    unsafe {
        SystemParametersInfoW(
            SPI_SETDESKWALLPAPER,
            0,
            wide_path.as_ptr() as *mut _,
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        );
    }
}

pub fn show_whiteout_toast(ico_path: &Path) {
    let mut toast = Toast::new(Toast::POWERSHELL_APP_ID)
        .title("Printstream #387 — Whiteout!")
        .text1("Wylosowano rzadki odwrócony pattern #387!")
        .sound(Some(Sound::Reminder))
        .duration(ToastDuration::Long);

    if ico_path.exists() {
        toast = toast.icon(ico_path, IconCrop::Square, "Printstream #387");
    }

    let _ = toast.show();
}

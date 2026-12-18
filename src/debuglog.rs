//! Скрытый файловый лог для отладки.
//! Пишется всегда в %LOCALAPPDATA%\device-price-finder\debug.log.
//! Открывается кнопкой "Лог" в интерфейсе.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};

static LOG_PATH: OnceLock<PathBuf> = OnceLock::new();
static WRITE_LOCK: Mutex<()> = Mutex::new(());
static DROPPED: AtomicUsize = AtomicUsize::new(0);

const MAX_LOG_BYTES: u64 = 2 * 1024 * 1024;

pub fn init() {
    let dir = std::env::var("LOCALAPPDATA")
        .map(|d| PathBuf::from(d).join("device-price-finder"))
        .unwrap_or_else(|_| PathBuf::from("."));
    let _ = fs::create_dir_all(&dir);
    let path = dir.join("debug.log");
    // Ротация: не даём файлу расти бесконечно
    if let Ok(meta) = fs::metadata(&path) {
        if meta.len() > MAX_LOG_BYTES {
            let _ = fs::rename(&path, dir.join("debug.old.log"));
        }
    }
    let _ = LOG_PATH.set(path);
    log("APP", "=== запуск ===");
}

pub fn path() -> Option<&'static PathBuf> {
    LOG_PATH.get()
}

/// [18.12.2026 17:05:23.123] [WB] сообщение
pub fn log(component: &str, msg: &str) {
    let Some(path) = LOG_PATH.get() else { return };
    let line = format!("[{}] [{}] {}\n", timestamp(), component, msg);
    let _guard = WRITE_LOCK.lock();
    // Открытие файла на каждую запись: простой и надёжный вариант для GUI-приложения
    match OpenOptions::new().create(true).append(true).open(path) {
        Ok(mut f) => {
            let _ = f.write_all(line.as_bytes());
        }
        Err(_) => {
            DROPPED.fetch_add(1, Ordering::Relaxed);
        }
    }
}

pub fn log_fmt(component: &str, args: std::fmt::Arguments<'_>) {
    log(component, &args.to_string());
}

fn timestamp() -> String {
    // Локальное время ОС (без ручных смещений)
    let st = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
    format!(
        "{:02}.{:02}.{} {:02}:{:02}:{:02}.{:03}",
        st.wDay, st.wMonth, st.wYear, st.wHour, st.wMinute, st.wSecond, st.wMilliseconds
    )
}

#[macro_export]
macro_rules! dlog {
    ($comp:expr, $($arg:tt)*) => {
        $crate::debuglog::log_fmt($comp, format_args!($($arg)*))
    };
}

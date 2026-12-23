#[allow(dead_code)]
mod app;
#[allow(dead_code)]
mod config;
#[allow(dead_code)]
mod error;
#[allow(dead_code)]
mod keys;
#[allow(dead_code)]
mod models;
#[allow(dead_code)]
mod protocols;
#[allow(dead_code)]
mod ssh;
#[allow(dead_code)]
mod storage;
mod ui;

use std::sync::OnceLock;

static TOKIO_RUNTIME: OnceLock<tokio::runtime::Runtime> = OnceLock::new();

pub fn runtime() -> &'static tokio::runtime::Runtime {
    TOKIO_RUNTIME.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("Failed to create Tokio runtime")
    })
}

fn install_panic_hook() {
    std::panic::set_hook(Box::new(|panic_info| {
        let backtrace = std::backtrace::Backtrace::force_capture();
        let message = format!("panic: {panic_info}\n\nbacktrace:\n{backtrace}\n");

        eprintln!("{message}");

        if let Some(path) = panic_log_path() {
            let _ = std::fs::write(path, message);
        }
    }));
}

fn panic_log_path() -> Option<std::path::PathBuf> {
    let path = config::config_dir().join("panic.log");
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    Some(path)
}

fn wipe_panic_log() {
    if let Some(path) = panic_log_path() {
        let _ = std::fs::remove_file(path);
    }
}

// C++ main window entry point
extern "C" {
    fn krustyssh_run_qt(argc: std::os::raw::c_int, argv: *mut *mut std::os::raw::c_char) -> std::os::raw::c_int;
}

fn main() {
    env_logger::init();
    install_panic_hook();
    wipe_panic_log();

    if let Err(e) = config::ensure_directories() {
        eprintln!("Failed to create application directories: {e}");
        std::process::exit(1);
    }

    // Initialize the Tokio runtime eagerly
    let _ = runtime();

    // Forward command line args to Qt
    let args: Vec<std::ffi::CString> = std::env::args()
        .map(|a| std::ffi::CString::new(a).unwrap())
        .collect();
    let mut argv: Vec<*mut std::os::raw::c_char> = args.iter()
        .map(|a| a.as_ptr() as *mut std::os::raw::c_char)
        .collect();
    let argc = argv.len() as std::os::raw::c_int;

    let exit_code = unsafe { krustyssh_run_qt(argc, argv.as_mut_ptr()) };
    std::process::exit(exit_code);
}

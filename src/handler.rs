use rustix::fs as os_fs;
use rustix::process::{self, Pid, Signal, WaitOptions};
use std::fs;
use std::thread;
use std::time::Duration;
use tracing::*;

pub fn handle_shutdown() {
    let mut pids = Vec::new();

    if let Ok(entries) = fs::read_dir("/proc") {
        for entry in entries.flatten() {
            if entry.file_type().is_ok_and(|ft| ft.is_dir())
                && let Some(raw_pid) = entry
                    .file_name()
                    .to_str()
                    .and_then(|n| n.parse::<i32>().ok())
                && let Some(pid) = Pid::from_raw(raw_pid)
                && !pid.is_init()
            {
                pids.push(pid);
            }
        }
    } else {
        error!("can't read /proc");
    }
    pids.retain(|&pid| process::kill_process(pid, Signal::TERM).is_ok());

    if !pids.is_empty() {
        thread::sleep(Duration::from_secs(2));

        while process::waitpid(None, WaitOptions::NOHANG)
            .ok()
            .flatten()
            .is_some()
        {}

        for pid in pids {
            if process::test_kill_process(pid).is_ok() {
                let _ = process::kill_process(pid, Signal::KILL);
            }
        }

        while process::waitpid(None, WaitOptions::NOHANG)
            .ok()
            .flatten()
            .is_some()
        {}
    }

    os_fs::sync();
}

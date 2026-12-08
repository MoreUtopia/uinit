use rustix::system::{self, RebootCommand};
use std::fs::OpenOptions;
use std::io::Write;
use tracing::*;

pub fn check_file(cmd: &str) {
    if let Ok(content) = std::fs::read_to_string(cmd) {
        let trimmed = content.trim();
        if trimmed.is_empty() {
            return;
        }

        if let Ok(mut f) = OpenOptions::new().write(true).open(cmd) {
            let _ = f.write_all(" ".repeat(content.len()).as_bytes());
        }

        match trimmed {
            "reboot" => {
                let _ = system::reboot(RebootCommand::Restart);
            }
            "poweroff" => {
                let _ = system::reboot(RebootCommand::PowerOff);
            }
            _ => warn!("unknown command: {trimmed}"),
        }
    }
}

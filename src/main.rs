use rustix::{
    process::{self as os_process, WaitOptions},
    system,
};
use std::fs;
use std::os::unix::net::UnixListener;
use std::process::{self, Command};
use tracing::*;
use tracing_subscriber::fmt;

mod cmd;
mod config;
mod handler;
mod info;
mod mount;

use crate::config::UinitConfig;
use crate::info::print_start;

const PATH: &str = "/etc/uinit.toml";
const DEFCONFIG: &str = include_str!("default.toml");
const SOCK_PATH: &str = "/tmp/init.sock";

fn main() {
    if !os_process::getpid().is_init() {
        eprintln!("process is not running as pid 1");
        process::exit(1);
    }

    fmt()
        .with_max_level(Level::TRACE)
        .with_ansi(true)
        .without_time()
        .init();

    let config: UinitConfig = match std::fs::read_to_string(PATH) {
        Ok(content) => match toml::from_str(&content) {
            Ok(config) => config,
            Err(error) => {
                error!("invalid config file {PATH}: {error}; using default configuration");
                toml::from_str(DEFCONFIG).expect("embedded default configuration is invalid")
            }
        },
        Err(error) => {
            error!("couldn't read config file {PATH}: {error}; using default configuration");
            toml::from_str(DEFCONFIG).expect("embedded default configuration is invalid")
        }
    };

    trace!("mounting fs");
    mount::setup_mounts();

    let _ = fs::remove_file(SOCK_PATH);
    let listener = UnixListener::bind(SOCK_PATH).expect("sockets are broken or something");
    listener
        .set_nonblocking(true)
        .expect("failed to set non blocking mode on socket");

    if let Some(hostname) = config.system.hostname.as_deref() {
        match system::sethostname(hostname.as_bytes()) {
            Ok(()) => trace!("hostname set to {hostname}"),
            Err(error) => error!("error when setting hostname: {error}"),
        }
    } else {
        trace!(
            "hostname set to kernel default: {}",
            system::uname().nodename().to_string_lossy()
        );
    }

    print_start();

    loop {
        if config.init.args.len() == 0 {
            info!(
                "running {} with no arguments",
                config.init.executable.display()
            );
        } else {
            info!(
                "running {} with args {}",
                config.init.executable.display(),
                config.init.args.join(" ")
            );
        }

        let child = Command::new(&config.init.executable)
            .args(&config.init.args)
            .envs(config.env.iter().map(|(k, v)| (k, v)))
            .spawn();

        match child {
            Ok(mut app) => loop {
                match app.try_wait() {
                    Ok(Some(status)) => {
                        if let Some(exit_code) = status.code() {
                            warn!("exited: {exit_code}");
                        }
                        break;
                    }
                    Ok(None) => {}
                    Err(e) => error!("error waiting for main process: {e}"),
                }

                while os_process::waitpid(None, WaitOptions::NOHANG)
                    .ok()
                    .flatten()
                    .is_some()
                {}

                cmd::check_socket(&listener);

                std::thread::sleep(std::time::Duration::from_millis(100));
            },
            Err(e) => {
                error!("init executable failed: {e}");
                trace!("starting again");
                std::thread::sleep(std::time::Duration::from_secs(1));
            }
        }
    }
}

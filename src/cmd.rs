use crate::handler;
use rustix::system::{self, RebootCommand};
use std::io::{ErrorKind, Read};
use std::os::unix::net::UnixListener;
use std::time::Duration;
use tracing::*;

pub fn check_socket(socket: &UnixListener) {
    loop {
        match socket.accept() {
            Ok((mut stream, _addr)) => {
                let _ = stream.set_read_timeout(Some(Duration::from_millis(100)));

                let mut buf = [0u8; 64];
                match stream.read(&mut buf) {
                    Ok(n) if n > 0 => {
                        let cmd = String::from_utf8_lossy(&buf[..n]);
                        let trimmed = cmd.trim();

                        match trimmed {
                            "reboot" => {
                                info!("received reboot command");
                                handler::handle_shutdown();
                                let _ = system::reboot(RebootCommand::Restart);
                            }
                            "poweroff" => {
                                info!("received poweroff command");
                                handler::handle_shutdown();
                                let _ = system::reboot(RebootCommand::PowerOff);
                            }
                            "" => {}
                            _ => {
                                warn!("unknown command: {trimmed}");
                            }
                        }
                    }
                    Ok(_) => {}
                    Err(e) => warn!("failed to read from client socket: {e}"),
                }
            }
            Err(ref e) if e.kind() == ErrorKind::WouldBlock => {
                break;
            }
            Err(e) => {
                error!("socket accept error: {e}");
                break;
            }
        }
    }
}

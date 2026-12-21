use rustix::system;
use tracing::*;

pub fn print_start() {
    println!("Starting uinit");

    let info = system::uname();
    info!("OS:            {}", info.sysname().to_string_lossy());
    info!("Hostname:      {}", info.nodename().to_string_lossy());
    info!("Release:       {}", info.release().to_string_lossy());
    info!("Version:       {}", info.version().to_string_lossy());
    info!("Arch:          {}", info.machine().to_string_lossy());
}

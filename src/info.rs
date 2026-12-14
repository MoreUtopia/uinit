use rustix::system::uname;
use tracing::info;

pub fn print_start() {
    println!("Starting uinit");

    let info = uname();
    info!("OS:            {}", info.sysname().to_string_lossy());
    info!("Hostname:      {}", info.nodename().to_string_lossy());
    info!("Release:       {}", info.release().to_string_lossy());
    info!("Version:       {}", info.version().to_string_lossy());
    info!("Arch:          {}", info.machine().to_string_lossy());
    info!("Arch:          {}", info.machine().to_string_lossy());
}

use std::env;
use std::io::Write;
use std::net::Shutdown;
use std::os::unix::net::UnixStream;
use std::process;
use std::time::Duration;

const SOCK_PATH: &str = "/tmp/init.sock";

fn print_help() {
    println!("Usage: uinitctl <COMMAND> [ARGS]");
    println!("Commands:");
    println!("  poweroff          Power off the system");
    println!("  reboot            Reboot the system");
}

fn send_cmd(cmd: &str) {
    let mut stream = UnixStream::connect(SOCK_PATH).unwrap_or_else(|e| {
        eprintln!("failed to connect to {SOCK_PATH}: {e}");
        process::exit(1);
    });

    let _ = stream.set_write_timeout(Some(Duration::from_secs(2)));

    if let Err(e) = writeln!(stream, "{cmd}") {
        eprintln!("failed to send command: {e}");
        process::exit(1);
    }

    let _ = stream.shutdown(Shutdown::Write);
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    match args.first().map(String::as_str) {
        Some("help") | None => {
            print_help();
        }
        Some(cmd @ ("poweroff" | "reboot")) => {
            send_cmd(cmd);
        }
        Some(other) => {
            eprintln!("unknown command '{other}'");
            print_help();
            process::exit(1);
        }
    }
}

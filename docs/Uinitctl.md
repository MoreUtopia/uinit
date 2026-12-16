# Uinitctl

`uinitctl` is a lightweight CLI utility used to send runtime commands to `uinit` (PID 1).

## Usage

```bash
uinit-ctl [OPTIONS]
```

### Available Commands

| Command | Description |
| :--- | :--- |
| `reboot` | Triggers `pre_shutdown` hooks and restarts the machine via `reboot(Restart)`. |
| `poweroff` | Triggers `pre_shutdown` hooks and powers off the machine via `reboot(PowerOff)`. |
| `help` | Prints help information or help for a specific subcommand. |

## IPC Mechanism

Because Utopia Kernel now supports UNIX Sockets, `uinitctl` communicates with PID 1 through a socket at `/tmp/init.sock`:

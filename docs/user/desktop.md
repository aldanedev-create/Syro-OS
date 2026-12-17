# Using the desktop

The graphical desktop is the default boot mode. The serial shell is available
by booting with `desktop=0` in `/syro.cmd`.

## Signing in

The graphical desktop always starts at a sign-in screen. Pick a user card
(`root` or `user`), enter the password, and press **Sign in** or Enter. The
demo accounts use the password **`syro`**; clicking the "Demo password" hint
fills it in for you. Wrong passwords show a red error and keep the login open.
The last signed-in user is remembered in `/disk/lastuser`.

Once signed in:
- **Ctrl+L** or the power menu's **Lock screen** locks the session. Enter the
  same password to return to your windows.
- **Log out** closes all windows and returns to sign-in.
- **Switch user** returns to sign-in while keeping the current session.
- The top-bar power button opens Shut down / Restart / Lock screen / Log out.
  Shut down and Restart ask for confirmation.

## Shell

The shell starts at `/`. Type `help` for the full list. Useful commands:

| Command | Description |
|---|---|
| `ls`, `cd`, `pwd`, `cat`, `echo` | Navigate and inspect files |
| `mkdir`, `touch`, `rm`, `cp`, `mv` | Manipulate files |
| `grep PATTERN FILE` | Print matching lines |
| `wc FILE` | Count lines, words and bytes |
| `head FILE [N]`, `tail FILE [N]` | Print the first or last lines |
| `sysinfo` | Neofetch-style system overview |
| `screenshot` | Save the framebuffer to `/disk/shot-N.ppm` (320x200) |
| `ps`, `free`, `uname`, `date`, `env`, `time` | System information |
| `ifconfig`, `ping IP` | Network information and ICMP echo |
| `services` | Show the health of all twelve services |
| `history`, `which CMD`, `man CMD` | Shell helpers |
| `smoketest` | Run the automated self-check |
| `shutdown`, `reboot` | Power management |

Output redirection works: `echo text > /disk/file.txt`.

## Graphical shell

The desktop combines a GNOME-style top bar with a Windows-style taskbar:

- **Top bar:** Activities button, active window title, status icons, clock, user, power.
- **Taskbar:** Start button, search box, task buttons for open windows, tray.
- **Start menu:** a search field and a pinned grid of the six built-in apps.
- **Windows:** minimize, maximize/restore and close controls; drag the title bar to move.
- **Desktop icons:** Home, Terminal, Settings and Trash.

## Built-in apps

- **Terminal** — a tabbed shell backed by the same command set as the serial console.
- **Files** — a file browser with a locations sidebar and icon view.
- **Editor** — a text editor with a line-number gutter and status bar.
- **Settings** — six categories: System, Personalization, Accounts, Time &
  language, Network and About. Wallpaper, accent and theme choices persist in
  `/disk/settings.cfg`.
- **Monitor** — memory usage, a live history sparkline, uptime and processes.
- **Hello** — a welcome app.

Settings wallpaper choices persist in `/etc/wallpaper`.

# Using OpenVM

## Launch a desktop

1. Choose 128, 256, or 512 MB of RAM. The default is 256 MB.
2. Optionally change the session name and network relay.
3. Select **Launch Linux** and allow the guest to boot.

The homepage downloads no emulator or OS image until launch. Progress reports measured asset bytes. After initialization, the display shows the guest's actual BIOS, bootloader, kernel, and graphical environment.

**Running** means the CPU is executing. **Graphical video active** means a video mode has been selected. Neither label guarantees that the desktop has finished starting.

## Use guest applications

The desktop includes ATerminal, the emelFM file manager, Beaver, Ted, and other applications supplied by Damn Small Linux. Open them from the desktop icons or guest menu.

Try these commands in a guest terminal:

```sh
uname -a
ls /home/dsl
echo hello > /home/dsl/hello.txt
vi /home/dsl/hello.txt
```

In `vi`, press `i` to edit, then **Escape**, type `:wq`, and press **Enter** to save and exit.

## Input and display

Click the display to send keyboard input to Linux. Use **Capture mouse** for uninterrupted relative PS/2 movement, particularly while dragging windows. **Escape** releases capture; **Ctrl + Alt + Escape** releases keyboard and mouse focus.

**Fit to viewport** preserves the guest's aspect ratio as the workspace changes size. **Native resolution** displays the guest at 1:1 scale. Fullscreen requires a user gesture and browser support.

Some shortcuts belong to your browser or operating system and cannot be redirected to the guest. The guest assumes a US keyboard layout.

## Temporary storage

Guest writes exist only in the current VM's memory. Restart, shutdown, navigation, or closing the tab discards them. Restart creates a new emulator instance and boots the original read-only image.

Your browser may cache original boot assets. That cache contains no guest filesystem modifications. The app remembers only your light/dark theme preference.

## Troubleshooting

| Symptom | What to check |
| --- | --- |
| Missing VM assets | Run `npm run setup:vm`, then retry the session. |
| Integrity check failed | Rerun setup. Do not bypass the checksum check; investigate any changed upstream asset. |
| Slow boot | Allow 30–90 seconds and close other heavy browser tabs. Emulation speed varies with hardware. |
| Keys go to the browser | Click inside the guest display. Reserved browser shortcuts may still apply. |
| Capture or fullscreen fails | Use ordinary mouse input or fitted display mode; browser permissions and support vary. |
| A legacy guest application stalls | Restart the temporary session. Use `vi` for the verified editing workflow. |
| A website fails to load | Follow the [networking guide](networking.md); legacy TLS and JavaScript support are limited. |

Mobile layouts are responsive, but a desktop browser with a hardware keyboard and mouse is the intended environment.

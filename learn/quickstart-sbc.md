# Prangri Pi Zero 2 W Kiosk Quickstart

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Draft, not verified on hardware
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-30
* **References:** [Quickstart](./quickstart.md) | [Example kiosk](../examples/README.md) | [Security Policy](../SECURITY.md) | [SBC Spec](../specs/sbc.md)

Use this guide to run the example kiosk `examples/sbc-kiosk/` on a Raspberry Pi Zero 2 W.

## 1. Verification State

No person has run these steps on a Raspberry Pi or on a DRM device. Issue `#316` tracks that run.

| Item | State |
| :--- | :--- |
| Build, lint, and host tests of the kiosk code | Checked on macOS and in an `aarch64` Debian bookworm container |
| Preview with `--render-ppm` | Checked in the same two places |
| Boot, KMS scanout, VT switch, keyboard input, and `C8` to `RGB565` retry | Not verified |
| Raspberry Pi OS settings, group access, and no-root operation | Not verified |
| Frame time, memory, and power on the Pi Zero 2 W | `Target` only |

## 2. Hardware

* Raspberry Pi Zero 2 W and a microSD card.
* A display with HDMI input and a mini-HDMI cable.
* A USB keyboard and a micro-USB OTG adapter.
* A network connection for SSH. You use SSH to stop the kiosk.

## 3. Install the OS Image

1. Write **Raspberry Pi OS Lite (64-bit)** to the card with Raspberry Pi Imager.
2. In Imager, set a user name, set the network, and enable SSH.
3. Boot the Pi.
4. Run `dpkg --print-architecture`. The output must be `arm64`.

Use the Lite image. A desktop session holds DRM master, and then the kiosk cannot take it.

## 4. Enable KMS

1. Run `grep '^dtoverlay=vc4-kms-v3d' /boot/firmware/config.txt`.
2. If there is no output, add the line `dtoverlay=vc4-kms-v3d` to that file and reboot.
3. Run `ls -l /dev/dri/`. A `card0` or `card1` node must show the group `video`.

Releases older than Raspberry Pi OS bookworm use `/boot/config.txt`.

## 5. Grant Device Access Without Root

The kiosk needs no root, no `sudo`, and no setuid bit.

1. Run `sudo usermod -aG video,input "$USER"`.
2. Log out and log in again.
3. Run `id -nG`. The output must include `video` and `input`.

Only this setup step uses `sudo`. Do not run the kiosk with `sudo`.

The `input` group lets each process of that user read all keyboards.
Use a dedicated user for the kiosk. See [Device Scope](../SECURITY.md#device-scope).

## 6. Build and Copy the Kiosk

The release archives do not include this kiosk or `srx-sbc-kms`. Build it from source.
The Pi Zero 2 W has 512 MB of memory, so build on a different computer.

1. Run this command from the repository root on a computer with Docker:

```bash
docker run --rm --platform linux/arm64 -v "$PWD":/src -w /src rust:1.101.0-slim-bookworm \
  cargo build --locked --release --manifest-path examples/sbc-kiosk/Cargo.toml --target-dir /src/target/pi
```

2. Copy the binary and the sample configuration to the Pi:

```bash
scp target/pi/release/sbc-kiosk examples/sbc-kiosk/kiosk.conf USER@PI_HOST:
```

3. On the Pi, install the configuration with `root` as the owner:

```bash
sudo install -D -m 644 -o root -g root kiosk.conf /etc/prangri/kiosk.conf
```

The kiosk user can read this file but cannot change it.

## 7. Find the Keyboard

The kiosk accepts only `/dev/input/eventN` paths. It rejects symlinks.

```bash
readlink -f /dev/input/by-id/*-event-kbd
```

The event number can change after a reboot.

## 8. Run the Kiosk

1. Log in on the Pi console with the keyboard. Do not use SSH for this step.
2. Run the kiosk:

```bash
./sbc-kiosk --config /etc/prangri/kiosk.conf --input /dev/input/event0
```

3. Type text. The text shows in the editor pane.
4. Press `F6` to change the color-vision-deficiency (CVD) colors.
5. To stop the kiosk, run `pkill -TERM -x sbc-kiosk` from an SSH session.

The kiosk turns the console keyboard off, so `Ctrl+C` does not stop it.
The kiosk exits and restores the console on `SIGTERM` or `SIGINT`.
`SIGKILL` or `SIGHUP` can leave the console blank. Reboot the Pi to recover.

The kiosk stops at start when it cannot control the console VT.
The `--allow-no-vt` flag skips that check for tests. Keys then also reach the console shell.
Do not use `--allow-no-vt` on a public kiosk.

This guide does not cover automatic start at boot.

## 9. Device Configuration

The file holds `key = value` lines. A `#` at the start of a line makes a comment.
A missing key uses its default. Without `--config`, all keys use their defaults.

| Key | Values | Default |
| :--- | :--- | :--- |
| `theme` | `<family>-dark` or `<family>-light` | `prangri-dark` |
| `cvd` | `on`, `off` | `off` |
| `resolution` | `auto`, or `WIDTHxHEIGHT` from `32x32` to `1920x1080` | `1280x720` |
| `format` | `auto`, `c8`, `rgb565` | `auto` |

The theme families are `sharbh`, `patra`, `sandhya`, `shunya`, `sutra`, `aranya`, `loha`, `yantra`, `shulni`, `prangri`, `mandrh`, and `hc`.

The file is at most 4096 bytes of printable ASCII and tabs.
The kiosk stops at start on an unknown key, a duplicate key, or an invalid value.
The error message gives the line number.

`resolution = auto` uses the first mode that the display reports.
When the display does not report the requested mode, the kiosk uses the first mode and prints a warning.
A mode larger than `1920x1080` stops the kiosk.

To check a configuration without a display, render one frame to a file:

```bash
./sbc-kiosk --config /etc/prangri/kiosk.conf --render-ppm frame.ppm
```

`SRX_DRM_DEVICE` selects a different DRM node, for example `/dev/dri/card1`.

## 10. `C8` and `RGB565` Scanout

| `format` | Behavior |
| :--- | :--- |
| `auto` | Uses `C8` when the plane reports `C8` and the CRTC reports `GAMMA_LUT`. Else uses `RGB565`. |
| `rgb565` | Uses `RGB565` and skips `C8`. |
| `c8` | Uses `C8`. Stops at start when `C8` is not available. |

With `auto`, a failed `C8` setup gets one more attempt in `RGB565`.
The setup covers the buffers, the framebuffer, the gamma table, and the first mode set.

The `srx-sbc-kms --probe` command prints the probe result for your display.
Build it from source with `--features sbc-kms`. It does not read the configuration file.

## 11. Problems

| Message | Action |
| :--- | :--- |
| `DRM device ... is unavailable: Permission denied` | Do section 5 again. |
| `DRM device ... is unavailable: No such file or directory` | Do section 4, or set `SRX_DRM_DEVICE`. |
| `DRM set_master failed` | Stop the program that holds the display, for example a desktop session. |
| `VT '/dev/tty' is unavailable` | Run the kiosk from the Pi console, not from SSH. |
| `evdev input device ... is unavailable` | Check the event number and the `input` group. |
| `exceeds the 1080p cap` | Set `resolution` to a mode that the display reports, at most `1920x1080`. |

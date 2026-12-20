# nupod

AirPods audio fix for the **iPod nano 7th generation (A1446)**, combining:
- [**blueth4w**](https://github.com/kilo2071/blueth4w): boot-time CFF font payload that patches the A2DP RTP timestamp calculation (`128 * frames` instead of milliseconds) and preserves Helvetica.
- [**NanoPods**](https://github.com/8bitdev0x8/NanoPods): Windows + WSL2 build and native Windows iTunes (`Shift + Check for Update`) installation workflow.
- **1.1.2 support**: adds `--device 1.1.2` (`ExploitConfigN7G`, `BT_BASE = 0x082B2BD4`, verified `pre = 0x4925` and `post = 0xf8d4` from decrypted `39A10023` `osos`).

> **⚠️ Use at your own risk.** Firmware modification can brick a device. No Apple firmware or third-party binaries are shipped in this repository.

---

## Tested setup

- **Device**: iPod nano 7th generation (**2015** refresh) on firmware **1.1.2 (`39A10023`)**
- **Headphones**: **AirPods Pro 2**

---

## Verified 1.1.2 constants (`39A10023`)

- IPSW: `iPod_1.1.2_39A10023.ipsw` (SHA1: `d3496a479261bd53b53c19c9709c53db18c86787`)
- Patch site: `0x082B2BD6` (28 bytes), aligned `BT_BASE = 0x082B2BD4`
- Surrounding halfwords verified in decrypted `osos`: `0x4925` (`0x082B2BD4`) and `0xf8d4` (`0x082B2BF2`)

---

## Build (WSL2 Ubuntu 24.04 / Linux / macOS)

Install build dependencies (Ubuntu/WSL2):

```bash
sudo apt update
sudo apt install -y build-essential git curl ca-certificates unzip \
  python3.12 python3.12-venv fontforge \
  binutils-arm-none-eabi gcc-arm-none-eabi pkg-config libssl-dev
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs -o /tmp/rustup-init.sh
sh /tmp/rustup-init.sh -y
source "$HOME/.cargo/env"
```

Build the patched `.MSE`:

```bash
# For 1.1.2:
bash release/build.sh --device 1.1.2 --ipsw ./iPod_1.1.2_39A10023.ipsw --out ./Firmware-nano7-112-btfix.MSE

# For 1.0.4:
bash release/build.sh --ipsw ./iPod_1.0.4_37A40005.ipsw --out ./Firmware-nano7-btfix.MSE
```

---

## Flash on Windows (iTunes `Shift + Check for Update`)

1. Back up exposed storage first (in Administrator PowerShell):
   ```powershell
   .\scripts\Backup-NanoWindows.ps1 -OutputPath 'C:\nupod\ipod-backup.img'
   ```
2. Package the repacked `.MSE` into an `.ipsw`:
   ```powershell
   .\scripts\Build-NanoIPSW.ps1 `
     -OriginalIPSW 'C:\nupod\iPod_1.1.2_39A10023.ipsw' `
     -PatchedMSE 'C:\nupod\Firmware-nano7-112-btfix.MSE' `
     -OutputIPSW 'C:\nupod\iPod_1.1.2_39A10023-btfix.ipsw' `
     -ExpectedSHA1 'd3496a479261bd53b53c19c9709c53db18c86787'
   ```
   *(For 1.0.4, omit `-ExpectedSHA1` to enforce the pinned 1.0.4 SHA1 check.)*
3. In iTunes, select the nano → **Summary** → hold **Shift** and click **Check for Update** → choose the packaged `.ipsw`.
4. After reboot, view any screen with a space in its subtitle/text (e.g. **Settings → About** or **Albums**) if needed, disable Bluetooth on nearby devices that may steal the AirPods connection, and test playback.
5. **Check the AirPods Pro 2 stem volume**: swipe up on the AirPods Pro 2 stem to raise the volume after patching. Sometimes the AirPods volume defaults to very low (nearly inaudible), which can make it look like the patch failed when audio is actually playing.

*(Alternatively, on Linux with DFU mode, use `sudo release/install.sh --backup` and `sudo release/install.sh --mse`.)*

---

## Credits

- [kilo2071/blueth4w](https://github.com/kilo2071/blueth4w)
- [8bitdev0x8/NanoPods](https://github.com/8bitdev0x8/NanoPods)
- [Merquice/NanoBtFix](https://github.com/Merquice/NanoBtFix)
- [CUB3D/ipod_sun](https://github.com/CUB3D/ipod_sun)
- [olievans123/nano7-untethered](https://github.com/olievans123/nano7-untethered)
- [freemyipod/wInd3x](https://github.com/freemyipod/wInd3x)

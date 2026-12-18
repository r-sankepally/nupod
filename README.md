# nupod

AirPods audio fix for the **iPod nano 7th generation (A1446)**, combining:
- [**blueth4w**](https://github.com/kilo2071/blueth4w): boot-time CFF font payload that patches the A2DP RTP timestamp calculation (`128 * frames` instead of milliseconds) and preserves Helvetica.
- [**NanoPods**](https://github.com/8bitdev0x8/NanoPods): Windows + WSL2 build and native Windows iTunes (`Shift + Check for Update`) installation workflow.
- **1.1.2 scaffold**: adds `--device 1.1.2` support (`ExploitConfigN7G` / `BT_BASE = 0x082B2BD4` from [NanoBtFix](https://github.com/Merquice/NanoBtFix)) with a safety guard requiring verified surrounding halfwords (`BT_PRE_HALFWORD` and `BT_POST_HALFWORD`).

> **⚠️ Use at your own risk.** Firmware modification can brick a device. No Apple firmware or third-party binaries are shipped in this repository.

---

## Before building for 1.1.2

Because the CFF exploit writes **4-byte aligned 32-bit words**, patching the 28-byte block at `0x082B2BD6` (`BT_BASE = 0x082B2BD4`) also overwrites:
- `BT_PRE_HALFWORD`: the 2 bytes at `0x082B2BD4..0x082B2BD5`
- `BT_POST_HALFWORD`: the 2 bytes at `0x082B2BF2..0x082B2BF3`

`ipod_sun` will **refuse to build** a 1.1.2 `--bt-patch` image unless both are provided from a decrypted 1.1.2 `osos` image (e.g. via `wInd3x decrypt` in DFU mode):

```bash
export BT_PRE_HALFWORD=0x....   # 2-byte LE hex at 0x082B2BD4
export BT_POST_HALFWORD=0x....  # 2-byte LE hex at 0x082B2BF2
```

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
# For 1.1.2 (with verified BT_PRE_HALFWORD and BT_POST_HALFWORD exported):
bash release/build.sh --device 1.1.2 --ipsw ./iPod_1.1.2_*.ipsw --out ./Firmware-nano7-112-btfix.MSE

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
     -OriginalIPSW 'C:\nupod\iPod_1.1.2.ipsw' `
     -PatchedMSE 'C:\nupod\Firmware-nano7-112-btfix.MSE' `
     -OutputIPSW 'C:\nupod\iPod_1.1.2-btfix.ipsw' `
     -ExpectedSHA1 'skip'
   ```
   *(For 1.0.4, omit `-ExpectedSHA1 'skip'` to enforce the pinned 1.0.4 SHA1 check.)*
3. In iTunes, select the nano → **Summary** → hold **Shift** and click **Check for Update** → choose the packaged `.ipsw`.

*(Alternatively, on Linux with DFU mode, use `sudo release/install.sh --backup` and `sudo release/install.sh --mse`.)*

---

## Credits

- [kilo2071/blueth4w](https://github.com/kilo2071/blueth4w)
- [8bitdev0x8/NanoPods](https://github.com/8bitdev0x8/NanoPods)
- [Merquice/NanoBtFix](https://github.com/Merquice/NanoBtFix)
- [CUB3D/ipod_sun](https://github.com/CUB3D/ipod_sun)
- [olievans123/nano7-untethered](https://github.com/olievans123/nano7-untethered)
- [freemyipod/wInd3x](https://github.com/freemyipod/wInd3x)

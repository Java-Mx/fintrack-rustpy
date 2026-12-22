# FinTrack-Rustpy — Windows Branding & Asset Mapping (`v0.1.0`)

All source branding materials reside unmodified in `FinTrack Logo/`. Derived Windows packaging formats (`.ico`, `.bmp`, and MSIX tile PNGs) are generated reproducibly by `packaging/windows/generate_assets.py` into `packaging/windows/assets/`.

## Official Source Assets (`FinTrack Logo/`)

| Source File | Dimensions | Color Mode | Role |
|---|---|---|---|
| `fintrack-midnight-icon.png` / `.svg` | 512 × 512 | RGBA (Midnight dark + blue-to-purple emblem) | Master application emblem |
| `fintrack-midnight-{16,24,32,48,64,128,256,512}.png` / `.svg` | 16 px – 512 px | RGBA | Size-tuned raster & vector icons |
| `fintrack-mono-icon.png` / `.svg` | 512 × 512 | RGBA (Monochrome white-on-midnight emblem) | Uninstaller branding |
| `fintrack-primary-lockup.png` / `.svg` | 1024 × 272 | RGBA (Emblem + pixel `FINTRACK` wordmark) | Documentation cover & lockup |

## Packaging Target Mapping

| Packaging Target | Source Asset(s) | Generated File | Format & Dimensions |
|---|---|---|---|
| **Main Application Icon** | `fintrack-midnight-{16,24,32,48,64,128,256}.png` | `packaging/windows/assets/fintrack-midnight.ico` | Multi-res ICO (16–256 px) |
| **Windows Executable Icon (`FinTrack.exe`)** | `fintrack-midnight.ico` via `packaging/windows/fintrack.rc` | Embedded PE `RT_GROUP_ICON` (`IDI_APP_ICON`) | Multi-res ICO |
| **Installer Branding (`SetupIconFile`)** | `fintrack-midnight.ico` | Embedded in `FinTrack-v0.1.0-Windows-x64-Setup.exe` | Multi-res ICO |
| **Installer Wizard Sidebar** | `fintrack-midnight-128.png` on `#080A0F -> #0F121C` gradient | `packaging/windows/assets/wizard-sidebar.bmp` | 24-bit BMP, 164 × 314 px |
| **Installer Wizard Header Banner** | `fintrack-midnight-48.png` on `#080A0F` | `packaging/windows/assets/wizard-banner.bmp` | 24-bit BMP, 55 × 58 px |
| **Start Menu Shortcut (`FinTrack (Midnight)`)** | `fintrack-midnight.ico` | Installed to `{app}\assets\fintrack-midnight.ico` | Multi-res ICO |
| **Uninstaller & Apps & Features Icon** | `fintrack-mono-icon.png` | `packaging/windows/assets/fintrack-mono.ico` | Multi-res ICO (16–256 px) |
| **MSIX Store Logo** | `fintrack-midnight-icon.png` | `packaging/windows/assets/msix/StoreLogo.png` | PNG, 50 × 50 px |
| **MSIX App List Icons** | `fintrack-midnight-{icon,24,48}.png` | `Square44x44Logo.png` + targetsize 24/48 unplated | PNG, 44 / 24 / 48 px |
| **MSIX Medium Tile** | `fintrack-midnight-icon.png` | `packaging/windows/assets/msix/Square150x150Logo.png` | PNG, 150 × 150 px |
| **MSIX Wide Tile** | `fintrack-midnight-icon.png` on `#080A0F` | `packaging/windows/assets/msix/Wide310x150Logo.png` | PNG, 310 × 150 px |
| **MSIX Splash Screen** | `fintrack-midnight-icon.png` on `#080A0F` | `packaging/windows/assets/msix/SplashScreen.png` | PNG, 620 × 300 px |
| **Documentation PDF Cover** | `fintrack-midnight-icon.png` + `fintrack-primary-lockup.png` | Embedded directly in `FinTrack-v0.1.0-Documentation.pdf` | High-DPI RGBA PNG |

## Integrity Rules

- Original files in `FinTrack Logo/` are **never** renamed, overwritten, or deleted by the build pipeline.
- Regenerate all derived Windows assets at any time with:

```powershell
python packaging/windows/generate_assets.py
```

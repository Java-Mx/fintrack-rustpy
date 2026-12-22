"""Generate Windows packaging icons, installer bitmaps, and MSIX assets
from the official branding assets in `FinTrack Logo/` without modifying originals."""

from pathlib import Path
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[2]
LOGO_DIR = ROOT / "FinTrack Logo"
OUT_DIR = ROOT / "packaging" / "windows" / "assets"
MSIX_DIR = OUT_DIR / "msix"

BG_DARK = (8, 10, 15)
BG_SURFACE = (15, 18, 28)
ACCENT_BLUE = (88, 166, 255)
ACCENT_PURPLE = (163, 113, 247)


def make_ico_from_pngs(sources: list[Path], out_path: Path) -> None:
    images = [Image.open(p).convert("RGBA") for p in sources]
    # Pillow writes all specified sizes cleanly when passed append_images
    sizes = [im.size for im in images]
    images[-1].save(
        out_path,
        format="ICO",
        sizes=sizes,
        append_images=images[:-1],
    )


def make_mono_ico(source: Path, out_path: Path) -> None:
    base = Image.open(source).convert("RGBA")
    sizes = [(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)]
    base.save(out_path, format="ICO", sizes=sizes)


def make_gradient_bg(w: int, h: int) -> Image.Image:
    img = Image.new("RGB", (w, h), BG_DARK)
    px = img.load()
    for y in range(h):
        t = y / max(1, h - 1)
        r = int(BG_DARK[0] * (1 - t) + BG_SURFACE[0] * t)
        g = int(BG_DARK[1] * (1 - t) + BG_SURFACE[1] * t)
        b = int(BG_DARK[2] * (1 - t) + BG_SURFACE[2] * t)
        for x in range(w):
            px[x, y] = (r, g, b)
    return img


def make_wizard_sidebar(out_path: Path) -> None:
    # Inno Setup classic WizardImageFile: 164x314 (also scales cleanly at DPI)
    w, h = 164, 314
    img = make_gradient_bg(w, h)
    draw = ImageDraw.Draw(img)

    # Subtle vertical accent hairline on right edge (blue -> purple gradient)
    for y in range(h):
        t = y / max(1, h - 1)
        r = int(ACCENT_BLUE[0] * (1 - t) + ACCENT_PURPLE[0] * t)
        g = int(ACCENT_BLUE[1] * (1 - t) + ACCENT_PURPLE[1] * t)
        b = int(ACCENT_BLUE[2] * (1 - t) + ACCENT_PURPLE[2] * t)
        draw.line([(w - 2, y), (w - 1, y)], fill=(r, g, b))

    # Official Midnight icon centered in upper portion
    icon = Image.open(LOGO_DIR / "fintrack-midnight-128.png").convert("RGBA")
    icon_resized = icon.resize((96, 96), Image.Resampling.LANCZOS)
    img.paste(icon_resized, ((w - 96) // 2, 54), icon_resized)

    # Subtle bottom accent bar
    draw.rectangle([28, 176, w - 30, 178], fill=(37, 43, 59))
    img.save(out_path, format="BMP")


def make_wizard_banner(out_path: Path) -> None:
    # Inno Setup WizardSmallImageFile: 55x58 24-bit BMP
    w, h = 55, 58
    img = Image.new("RGB", (w, h), BG_DARK)
    icon = Image.open(LOGO_DIR / "fintrack-midnight-48.png").convert("RGBA")
    icon_resized = icon.resize((44, 44), Image.Resampling.LANCZOS)
    img.paste(icon_resized, ((w - 44) // 2, (h - 44) // 2), icon_resized)
    img.save(out_path, format="BMP")


def make_square_png(source: Path, size: int, out_path: Path, pad_ratio: float = 0.0) -> None:
    base = Image.open(source).convert("RGBA")
    if pad_ratio <= 0.0:
        resized = base.resize((size, size), Image.Resampling.LANCZOS)
        resized.save(out_path, format="PNG")
    else:
        canvas = Image.new("RGBA", (size, size), (0, 0, 0, 0))
        inner = max(1, int(round(size * (1.0 - 2.0 * pad_ratio))))
        resized = base.resize((inner, inner), Image.Resampling.LANCZOS)
        offset = (size - inner) // 2
        canvas.paste(resized, (offset, offset), resized)
        canvas.save(out_path, format="PNG")


def make_wide_png(w: int, h: int, out_path: Path) -> None:
    canvas = Image.new("RGBA", (w, h), (*BG_DARK, 255))
    icon = Image.open(LOGO_DIR / "fintrack-midnight-icon.png").convert("RGBA")
    icon_sz = int(h * 0.56)
    icon_r = icon.resize((icon_sz, icon_sz), Image.Resampling.LANCZOS)
    canvas.paste(icon_r, ((w - icon_sz) // 2, (h - icon_sz) // 2), icon_r)
    canvas.save(out_path, format="PNG")


def main() -> None:
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    MSIX_DIR.mkdir(parents=True, exist_ok=True)

    # 1. Multi-resolution Midnight application ICO (used by .exe, installer, Start Menu)
    midnight_pngs = [
        LOGO_DIR / f"fintrack-midnight-{sz}.png"
        for sz in (16, 24, 32, 48, 64, 128, 256)
    ]
    make_ico_from_pngs(midnight_pngs, OUT_DIR / "fintrack-midnight.ico")

    # 2. Multi-resolution Monochrome uninstaller ICO
    make_mono_ico(LOGO_DIR / "fintrack-mono-icon.png", OUT_DIR / "fintrack-mono.ico")

    # 3. Inno Setup wizard sidebar & small header banner BMPs
    make_wizard_sidebar(OUT_DIR / "wizard-sidebar.bmp")
    make_wizard_banner(OUT_DIR / "wizard-banner.bmp")

    # 4. MSIX VisualAssets
    midnight_512 = LOGO_DIR / "fintrack-midnight-icon.png"
    make_square_png(midnight_512, 50, MSIX_DIR / "StoreLogo.png")
    make_square_png(midnight_512, 44, MSIX_DIR / "Square44x44Logo.png")
    make_square_png(
        LOGO_DIR / "fintrack-midnight-24.png",
        24,
        MSIX_DIR / "Square44x44Logo.targetsize-24_altform-unplated.png",
    )
    make_square_png(
        LOGO_DIR / "fintrack-midnight-48.png",
        48,
        MSIX_DIR / "Square44x44Logo.targetsize-48_altform-unplated.png",
    )
    make_square_png(midnight_512, 150, MSIX_DIR / "Square150x150Logo.png", pad_ratio=0.14)
    make_wide_png(310, 150, MSIX_DIR / "Wide310x150Logo.png")
    make_wide_png(620, 300, MSIX_DIR / "SplashScreen.png")

    print("Generated Windows packaging assets in:", OUT_DIR)


if __name__ == "__main__":
    main()

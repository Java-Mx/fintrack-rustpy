"""Render verified TestBackend .frame dumps into crisp high-DPI PNG screenshots
for FinTrack-Rustpy Official Documentation."""

from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

FRAMES_DIR = Path(
    r"C:\Users\Urmila Mahor\.gemini\antigravity\brain\75c4c7a6-a279-47df-90c8-fcd1d41ddd80\scratch\frames_manual"
)
OUT_DIR = Path(__file__).resolve().parent / "screenshots"

MAPPING = {
    "v5_01_home_120x40": "01-homepage.png",
    "v5_03_dashboard_120x40": "02-dashboard.png",
    "v5_15_transactions_120x40": "03-transactions.png",
    "v5_14_dialog_transaction_120x40": "04-add-transaction.png",
    "v5_13_contributions_120x40": "05-contributions.png",
    "v5_12_debtors_120x40": "06-debtors.png",
    "v5_16_reports_120x40": "07-reports.png",
    "v5_09_tools_month_end_120x40": "08-tools-month-end.png",
    "v5_17_settings_general_120x40": "09-settings-general.png",
    "v5_05_settings_appearance_120x40": "10-settings-appearance.png",
    "v5_18_settings_backup_120x40": "11-settings-backup.png",
}


def load_font(size: int, bold: bool = False):
    candidates = [
        r"C:\Windows\Fonts\JetBrainsMono-Bold.ttf" if bold else r"C:\Windows\Fonts\JetBrainsMono-Regular.ttf",
        r"C:\Windows\Fonts\consolab.ttf" if bold else r"C:\Windows\Fonts\consola.ttf",
        r"C:\Windows\Fonts\CascadiaMono.ttf",
    ]
    for p in candidates:
        if Path(p).exists():
            return ImageFont.truetype(p, size)
    return ImageFont.load_default()


def render_frame(src: Path, dst: Path) -> None:
    lines = src.read_text(encoding="utf-8").splitlines()
    w, h = map(int, lines[0].split())
    cw, ch = 12, 24
    pad = 16
    img = Image.new("RGB", (w * cw + pad * 2, h * ch + pad * 2), (8, 10, 15))
    draw = ImageDraw.Draw(img)
    font_reg = load_font(19, bold=False)
    font_bold = load_font(19, bold=True)

    idx = 1
    for y in range(h):
        for x in range(w):
            fg, bg, bold, under, sym = lines[idx].split("\t")
            idx += 1
            x0, y0 = pad + x * cw, pad + y * ch
            draw.rectangle([x0, y0, x0 + cw, y0 + ch], fill=bg)
            if sym == "█":
                draw.rectangle([x0, y0, x0 + cw, y0 + ch], fill=fg)
            elif sym == "▀":
                draw.rectangle([x0, y0, x0 + cw, y0 + ch // 2], fill=fg)
            elif sym == "▄":
                draw.rectangle([x0, y0 + ch // 2, x0 + cw, y0 + ch], fill=fg)
            elif sym == "─":
                cy = y0 + ch // 2
                draw.line([x0, cy, x0 + cw, cy], fill=fg, width=1)
            elif sym == "│":
                cx = x0 + cw // 2
                draw.line([cx, y0, cx, y0 + ch], fill=fg, width=1)
            elif sym == "╭":
                cx, cy = x0 + cw // 2, y0 + ch // 2
                draw.line([cx, cy, x0 + cw, cy], fill=fg, width=1)
                draw.line([cx, cy, cx, y0 + ch], fill=fg, width=1)
            elif sym == "╮":
                cx, cy = x0 + cw // 2, y0 + ch // 2
                draw.line([x0, cy, cx, cy], fill=fg, width=1)
                draw.line([cx, cy, cx, y0 + ch], fill=fg, width=1)
            elif sym == "╰":
                cx, cy = x0 + cw // 2, y0 + ch // 2
                draw.line([cx, y0, cx, cy], fill=fg, width=1)
                draw.line([cx, cy, x0 + cw, cy], fill=fg, width=1)
            elif sym == "╯":
                cx, cy = x0 + cw // 2, y0 + ch // 2
                draw.line([cx, y0, cx, cy], fill=fg, width=1)
                draw.line([x0, cy, cx, cy], fill=fg, width=1)
            elif sym.strip():
                draw.text((x0, y0 + 2), sym, fill=fg, font=font_bold if bold == "1" else font_reg)
            if under == "1":
                draw.line([x0, y0 + ch - 2, x0 + cw, y0 + ch - 2], fill=fg, width=1)

    img.save(dst, format="PNG", optimize=True)


def main() -> None:
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    for frame_name, out_name in MAPPING.items():
        src = FRAMES_DIR / f"{frame_name}.frame"
        if not src.exists():
            raise FileNotFoundError(f"Missing frame: {src}")
        dst = OUT_DIR / out_name
        render_frame(src, dst)
        print(f"Rendered {dst.name}")


if __name__ == "__main__":
    main()

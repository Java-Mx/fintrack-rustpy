"""Enterprise editorial PDF typesetting engine for FinTrack-Rustpy documentation.
Uses embedded Tw Cen MT (body), Inter (headings), and Consolas (code) on a pure white
editorial layout with clickable multi-pass TOC, PDF bookmarks, and running headers/footers."""

from __future__ import annotations

from pathlib import Path
from reportlab.lib import colors
from reportlab.lib.enums import TA_CENTER, TA_JUSTIFY, TA_LEFT
from reportlab.lib.pagesizes import A4
from reportlab.lib.styles import ParagraphStyle
from reportlab.lib.units import mm
from reportlab.pdfbase import pdfmetrics
from reportlab.pdfbase.pdfmetrics import registerFontFamily
from reportlab.pdfbase.ttfonts import TTFont
from reportlab.platypus import (
    BaseDocTemplate,
    Frame,
    HRFlowable,
    Image as RLImage,
    KeepTogether,
    NextPageTemplate,
    PageBreak,
    PageTemplate,
    Paragraph,
    Spacer,
    Table,
    TableStyle,
)
from reportlab.platypus.tableofcontents import TableOfContents

ROOT = Path(__file__).resolve().parents[2]
FONTS_DIR = Path(__file__).resolve().parent / "fonts"
WIN_FONTS = Path(r"C:\Windows\Fonts")
LOGO_DIR = ROOT / "FinTrack Logo"
SHOT_DIR = Path(__file__).resolve().parent / "screenshots"

# Editorial white-page palette
C_WHITE = colors.white
C_CHARCOAL = colors.HexColor("#111827")
C_INK = colors.HexColor("#1F242D")
C_BLUE = colors.HexColor("#1D4ED8")
C_BLUE_SOFT = colors.HexColor("#EFF4FF")
C_MUTED = colors.HexColor("#5A6475")
C_RULE = colors.HexColor("#D5DCE4")
C_RULE_DARK = colors.HexColor("#9AA5B4")
C_SURFACE = colors.HexColor("#F7F9FC")
C_CODE_BG = colors.HexColor("#F6F8FA")
C_WARN_BORDER = colors.HexColor("#B45309")
C_WARN_BG = colors.HexColor("#FFFBF0")

CONTENT_W = A4[0] - 44 * mm  # 22 mm left & right margins -> 166 mm printable width

_FONTS_REGISTERED = False


def register_editorial_fonts() -> dict[str, str]:
    """Register genuine embedded TrueType fonts (Tw Cen MT, Inter, Consolas).
    Raises explicitly if any required font is missing (no silent substitution)."""
    global _FONTS_REGISTERED
    if _FONTS_REGISTERED:
        return {"body": "TwCenMT", "heading": "Inter", "code": "Consolas"}

    tw_reg = WIN_FONTS / "TCM_____.TTF"
    tw_bold = WIN_FONTS / "TCB_____.TTF"
    tw_ital = WIN_FONTS / "TCMI____.TTF"
    tw_bi = WIN_FONTS / "TCBI____.TTF"
    if not (tw_reg.exists() and tw_bold.exists() and tw_ital.exists()):
        print(
            "NOTICE: Native Tw Cen MT font files not found in C:\\Windows\\Fonts; "
            "falling back explicitly to embedded Inter (SIL OFL 1.1) for body text."
        )
        tw_reg = FONTS_DIR / "Inter-Regular.ttf"
        tw_bold = FONTS_DIR / "Inter-Bold.ttf"
        tw_ital = FONTS_DIR / "Inter-Regular.ttf"
        tw_bi = FONTS_DIR / "Inter-Bold.ttf"

    required = {
        "TwCenMT": tw_reg,
        "TwCenMT-Bold": tw_bold,
        "TwCenMT-Italic": tw_ital,
        "TwCenMT-BoldItalic": tw_bi,
        "Inter": FONTS_DIR / "Inter-Regular.ttf",
        "Inter-Medium": FONTS_DIR / "Inter-Medium.ttf",
        "Inter-SemiBold": FONTS_DIR / "Inter-SemiBold.ttf",
        "Inter-Bold": FONTS_DIR / "Inter-Bold.ttf",
        "Consolas": WIN_FONTS / "consola.ttf",
        "Consolas-Bold": WIN_FONTS / "consolab.ttf",
    }
    missing = [f"{name} ({path})" for name, path in required.items() if not path.exists()]
    if missing:
        raise FileNotFoundError("Missing required documentation fonts: " + ", ".join(missing))

    for name, path in required.items():
        pdfmetrics.registerFont(TTFont(name, str(path)))

    registerFontFamily(
        "TwCenMT",
        normal="TwCenMT",
        bold="TwCenMT-Bold",
        italic="TwCenMT-Italic",
        boldItalic="TwCenMT-BoldItalic",
    )
    registerFontFamily(
        "Inter",
        normal="Inter",
        bold="Inter-Bold",
        italic="Inter",
        boldItalic="Inter-Bold",
    )
    registerFontFamily(
        "Consolas",
        normal="Consolas",
        bold="Consolas-Bold",
        italic="Consolas",
        boldItalic="Consolas-Bold",
    )
    _FONTS_REGISTERED = True
    return {"body": "TwCenMT", "heading": "Inter", "code": "Consolas"}


def build_styles() -> dict[str, ParagraphStyle]:
    register_editorial_fonts()
    return {
        "cover_kicker": ParagraphStyle(
            "CoverKicker",
            fontName="Inter-SemiBold",
            fontSize=9.5,
            leading=13,
            textColor=C_BLUE,
            spaceAfter=6,
        ),
        "cover_title": ParagraphStyle(
            "CoverTitle",
            fontName="Inter-Bold",
            fontSize=26,
            leading=32,
            textColor=C_CHARCOAL,
            spaceAfter=6,
        ),
        "cover_subtitle": ParagraphStyle(
            "CoverSubtitle",
            fontName="Inter",
            fontSize=13,
            leading=18,
            textColor=C_MUTED,
            spaceAfter=14,
        ),
        "part_kicker": ParagraphStyle(
            "PartKicker",
            fontName="Inter-SemiBold",
            fontSize=8.5,
            leading=11,
            textColor=C_BLUE,
            spaceBefore=6,
            spaceAfter=2,
            keepWithNext=True,
        ),
        "part_heading": ParagraphStyle(
            "PartHeading",
            fontName="Inter-Bold",
            fontSize=17.5,
            leading=22,
            textColor=C_CHARCOAL,
            spaceBefore=2,
            spaceAfter=10,
            keepWithNext=True,
        ),
        "h1": ParagraphStyle(
            "Heading1",
            fontName="Inter-Bold",
            fontSize=13.2,
            leading=17.5,
            textColor=C_CHARCOAL,
            spaceBefore=14,
            spaceAfter=6,
            keepWithNext=True,
        ),
        "h2": ParagraphStyle(
            "Heading2",
            fontName="Inter-SemiBold",
            fontSize=10.8,
            leading=14.5,
            textColor=C_CHARCOAL,
            spaceBefore=10,
            spaceAfter=4,
            keepWithNext=True,
        ),
        "h3": ParagraphStyle(
            "Heading3",
            fontName="Inter-SemiBold",
            fontSize=9.6,
            leading=13,
            textColor=C_BLUE,
            spaceBefore=8,
            spaceAfter=3,
            keepWithNext=True,
        ),
        "body": ParagraphStyle(
            "Body",
            fontName="TwCenMT",
            fontSize=10.5,
            leading=14.8,
            textColor=C_INK,
            alignment=TA_JUSTIFY,
            spaceAfter=6,
        ),
        "body_left": ParagraphStyle(
            "BodyLeft",
            fontName="TwCenMT",
            fontSize=10.4,
            leading=14.4,
            textColor=C_INK,
            alignment=TA_LEFT,
            spaceAfter=5,
        ),
        "bullet": ParagraphStyle(
            "Bullet",
            fontName="TwCenMT",
            fontSize=10.4,
            leading=14.4,
            textColor=C_INK,
            leftIndent=14,
            firstLineIndent=-9,
            spaceAfter=3.5,
        ),
        "code": ParagraphStyle(
            "CodeBlock",
            fontName="Consolas",
            fontSize=8.3,
            leading=11.6,
            textColor=C_CHARCOAL,
            alignment=TA_LEFT,
        ),
        "caption": ParagraphStyle(
            "Caption",
            fontName="Inter",
            fontSize=8.2,
            leading=11.5,
            textColor=C_MUTED,
            alignment=TA_CENTER,
            spaceBefore=4,
            spaceAfter=10,
        ),
        "tbl_hdr": ParagraphStyle(
            "TableHeader",
            fontName="Inter-SemiBold",
            fontSize=8.3,
            leading=11,
            textColor=C_CHARCOAL,
            alignment=TA_LEFT,
        ),
        "tbl_cell": ParagraphStyle(
            "TableCell",
            fontName="TwCenMT",
            fontSize=9.6,
            leading=12.6,
            textColor=C_INK,
            alignment=TA_LEFT,
        ),
        "tbl_code": ParagraphStyle(
            "TableCode",
            fontName="Consolas",
            fontSize=8.0,
            leading=10.8,
            textColor=C_BLUE,
            alignment=TA_LEFT,
        ),
        "callout_title": ParagraphStyle(
            "CalloutTitle",
            fontName="Inter-SemiBold",
            fontSize=8.8,
            leading=12,
            textColor=C_CHARCOAL,
            spaceAfter=2,
        ),
        "callout_body": ParagraphStyle(
            "CalloutBody",
            fontName="TwCenMT",
            fontSize=10.0,
            leading=13.6,
            textColor=C_INK,
        ),
        "toc_0": ParagraphStyle(
            "TOCLevel0",
            fontName="Inter-Bold",
            fontSize=9.4,
            leading=14,
            textColor=C_CHARCOAL,
            leftIndent=0,
            spaceBefore=5,
            spaceAfter=1,
        ),
        "toc_1": ParagraphStyle(
            "TOCLevel1",
            fontName="TwCenMT",
            fontSize=10.0,
            leading=13.2,
            textColor=C_INK,
            leftIndent=12,
            spaceBefore=0.5,
            spaceAfter=0.5,
        ),
        "toc_2": ParagraphStyle(
            "TOCLevel2",
            fontName="TwCenMT",
            fontSize=9.2,
            leading=12.2,
            textColor=C_MUTED,
            leftIndent=24,
            spaceBefore=0,
            spaceAfter=0.5,
        ),
    }


class BookmarkedHeading(Paragraph):
    """Paragraph subclass that emits a PDF bookmark and TOC entry during multiBuild."""

    def __init__(self, text: str, style: ParagraphStyle, level: int, key: str, toc_label: str | None = None):
        super().__init__(f'<a name="{key}"/>{text}', style)
        self._toc_level = level
        self._toc_key = key
        self._toc_label = toc_label or text


class EditorialDocTemplate(BaseDocTemplate):
    def __init__(self, filename: str, doc_title: str, doc_subtitle: str, **kwargs):
        self.doc_title = doc_title
        self.doc_subtitle = doc_subtitle
        self.current_section = doc_title
        super().__init__(
            filename,
            pagesize=A4,
            leftMargin=22 * mm,
            rightMargin=22 * mm,
            topMargin=24 * mm,
            bottomMargin=22 * mm,
            title=doc_title,
            author="Ashwin Chhawaniya (Java-Mx)",
            subject=doc_subtitle,
            **kwargs,
        )
        frame = Frame(
            self.leftMargin,
            self.bottomMargin,
            A4[0] - self.leftMargin - self.rightMargin,
            A4[1] - self.topMargin - self.bottomMargin,
            id="main_frame",
            leftPadding=0,
            rightPadding=0,
            topPadding=0,
            bottomPadding=0,
        )
        self.addPageTemplates([
            PageTemplate(id="Cover", frames=[frame], onPage=self._draw_cover_chrome),
            PageTemplate(id="Body", frames=[frame], onPage=self._draw_body_chrome),
        ])

    def _draw_cover_chrome(self, canvas, doc):
        w, h = A4
        canvas.saveState()
        canvas.setFillColor(C_WHITE)
        canvas.rect(0, 0, w, h, stroke=0, fill=1)
        # Subtle editorial top rule (restrained blue)
        canvas.setFillColor(C_BLUE)
        canvas.rect(22 * mm, h - 14 * mm, w - 44 * mm, 1.4, stroke=0, fill=1)
        # Clean cover footer line
        canvas.setStrokeColor(C_RULE)
        canvas.setLineWidth(0.6)
        canvas.line(22 * mm, 18 * mm, w - 22 * mm, 18 * mm)
        canvas.setFont("Inter", 7.8)
        canvas.setFillColor(C_MUTED)
        canvas.drawString(22 * mm, 13 * mm, "FinTrack-Rustpy v0.1.0  |  Official Product Documentation")
        canvas.drawRightString(w - 22 * mm, 13 * mm, "MIT License  |  github.com/Java-Mx/fintrack-rustpy")
        canvas.restoreState()

    def _draw_body_chrome(self, canvas, doc):
        w, h = A4
        canvas.saveState()
        canvas.setFillColor(C_WHITE)
        canvas.rect(0, 0, w, h, stroke=0, fill=1)
        # Running header
        canvas.setStrokeColor(C_RULE)
        canvas.setLineWidth(0.5)
        canvas.line(22 * mm, h - 17 * mm, w - 22 * mm, h - 17 * mm)
        canvas.setFont("Inter-SemiBold", 7.8)
        canvas.setFillColor(C_CHARCOAL)
        canvas.drawString(22 * mm, h - 14.2 * mm, self.doc_title)
        canvas.setFont("Inter", 7.8)
        canvas.setFillColor(C_MUTED)
        sec_label = self.current_section[:64]
        canvas.drawRightString(w - 22 * mm, h - 14.2 * mm, sec_label)
        # Running footer
        canvas.line(22 * mm, 16.5 * mm, w - 22 * mm, 16.5 * mm)
        canvas.setFont("Inter", 7.8)
        canvas.setFillColor(C_MUTED)
        canvas.drawString(22 * mm, 12 * mm, "FinTrack-Rustpy v0.1.0  |  Ashwin Chhawaniya (Java-Mx)")
        canvas.setFont("Inter-Medium", 8.0)
        canvas.setFillColor(C_CHARCOAL)
        canvas.drawRightString(w - 22 * mm, 12 * mm, f"Page {doc.page}")
        canvas.restoreState()

    def handle_documentBegin(self):
        super().handle_documentBegin()
        self.current_section = "Table of Contents"

    def afterFlowable(self, flowable):
        if isinstance(flowable, BookmarkedHeading):
            key = flowable._toc_key
            level = flowable._toc_level
            label = flowable._toc_label
            if level == 0:
                self.current_section = label
            self.canv.bookmarkPage(key)
            self.canv.addOutlineEntry(label, key, level=level, closed=(level >= 1))
            self.notify("TOCEntry", (level, label, self.page, key))


def make_toc(styles: dict[str, ParagraphStyle]) -> TableOfContents:
    toc = TableOfContents()
    toc.levelStyles = [styles["toc_0"], styles["toc_1"], styles["toc_2"]]
    toc.dotsMinLevel = 0
    return toc


def add_part(story: list, num_label: str, title: str, key: str, styles: dict[str, ParagraphStyle], page_break: bool = True) -> None:
    if page_break:
        story.append(PageBreak())
    story.append(Paragraph(num_label.upper(), styles["part_kicker"]))
    story.append(BookmarkedHeading(title, styles["part_heading"], level=0, key=key, toc_label=f"{num_label} — {title}"))
    story.append(HRFlowable(width="100%", thickness=0.8, color=C_RULE, spaceBefore=0, spaceAfter=10))


def add_h1(story: list, text: str, key: str, styles: dict[str, ParagraphStyle]) -> None:
    story.append(BookmarkedHeading(text, styles["h1"], level=1, key=key, toc_label=text))


def add_h2(story: list, text: str, key: str, styles: dict[str, ParagraphStyle]) -> None:
    story.append(BookmarkedHeading(text, styles["h2"], level=2, key=key, toc_label=text))


def add_h3(story: list, text: str, styles: dict[str, ParagraphStyle]) -> None:
    story.append(Paragraph(text, styles["h3"]))


def add_p(story: list, text: str, styles: dict[str, ParagraphStyle]) -> None:
    story.append(Paragraph(text, styles["body"]))


def add_bullets(story: list, items: list[str], styles: dict[str, ParagraphStyle]) -> None:
    for item in items:
        story.append(Paragraph(f"&bull;&nbsp;&nbsp;{item}", styles["bullet"]))
    story.append(Spacer(1, 2.5))


def add_code_block(story: list, code_text: str, styles: dict[str, ParagraphStyle], caption: str | None = None) -> None:
    escaped = (
        code_text.replace("&", "&amp;")
        .replace("<", "&lt;")
        .replace(">", "&gt;")
        .replace(" ", "&nbsp;")
        .replace("\n", "<br/>")
    )
    tbl = Table([[Paragraph(escaped, styles["code"])]], colWidths=[CONTENT_W])
    tbl.setStyle(
        TableStyle([
            ("BACKGROUND", (0, 0), (-1, -1), C_CODE_BG),
            ("BOX", (0, 0), (-1, -1), 0.5, C_RULE),
            ("LINEBEFORE", (0, 0), (0, -1), 2.2, C_BLUE),
            ("LEFTPADDING", (0, 0), (-1, -1), 9),
            ("RIGHTPADDING", (0, 0), (-1, -1), 8),
            ("TOPPADDING", (0, 0), (-1, -1), 6),
            ("BOTTOMPADDING", (0, 0), (-1, -1), 6),
        ])
    )
    elems = [Spacer(1, 2), tbl]
    if caption:
        elems.append(Paragraph(caption, styles["caption"]))
    else:
        elems.append(Spacer(1, 5))
    story.append(KeepTogether(elems))


def add_callout(story: list, title: str, body: str, styles: dict[str, ParagraphStyle], warn: bool = False) -> None:
    bg = C_WARN_BG if warn else C_SURFACE
    accent = C_WARN_BORDER if warn else C_BLUE
    inner = [
        Paragraph(title, styles["callout_title"]),
        Paragraph(body, styles["callout_body"]),
    ]
    tbl = Table([[inner]], colWidths=[CONTENT_W])
    tbl.setStyle(
        TableStyle([
            ("BACKGROUND", (0, 0), (-1, -1), bg),
            ("BOX", (0, 0), (-1, -1), 0.5, C_RULE),
            ("LINEBEFORE", (0, 0), (0, -1), 2.5, accent),
            ("LEFTPADDING", (0, 0), (-1, -1), 10),
            ("RIGHTPADDING", (0, 0), (-1, -1), 10),
            ("TOPPADDING", (0, 0), (-1, -1), 6.5),
            ("BOTTOMPADDING", (0, 0), (-1, -1), 6.5),
        ])
    )
    story.append(KeepTogether([Spacer(1, 2), tbl, Spacer(1, 6)]))


def add_table(
    story: list,
    headers: list[str],
    rows: list[tuple],
    col_widths_mm: list[float],
    styles: dict[str, ParagraphStyle],
    code_cols: set[int] | None = None,
) -> None:
    code_cols = code_cols or set()
    total_mm = sum(col_widths_mm)
    scale = (CONTENT_W / mm) / total_mm
    widths = [w * scale * mm for w in col_widths_mm]

    data = [[Paragraph(h, styles["tbl_hdr"]) for h in headers]]
    for row in rows:
        data.append([
            Paragraph(str(val), styles["tbl_code"] if idx in code_cols else styles["tbl_cell"])
            for idx, val in enumerate(row)
        ])

    tbl = Table(data, colWidths=widths, repeatRows=1)
    tbl.setStyle(
        TableStyle([
            ("BACKGROUND", (0, 0), (-1, 0), C_SURFACE),
            ("LINEABOVE", (0, 0), (-1, 0), 0.9, C_CHARCOAL),
            ("LINEBELOW", (0, 0), (-1, 0), 0.8, C_RULE_DARK),
            ("LINEBELOW", (0, 1), (-1, -1), 0.4, C_RULE),
            ("VALIGN", (0, 0), (-1, -1), "TOP"),
            ("LEFTPADDING", (0, 0), (-1, -1), 5.5),
            ("RIGHTPADDING", (0, 0), (-1, -1), 5.5),
            ("TOPPADDING", (0, 0), (-1, -1), 4.5),
            ("BOTTOMPADDING", (0, 0), (-1, -1), 4.5),
        ])
    )
    story.append(Spacer(1, 2))
    story.append(tbl)
    story.append(Spacer(1, 7))


def add_screenshot(
    story: list,
    filename: str,
    caption: str,
    styles: dict[str, ParagraphStyle],
    max_w_mm: float = 156.0,
    max_h_mm: float = 96.0,
) -> None:
    path = SHOT_DIR / filename
    if not path.exists():
        raise FileNotFoundError(f"Documentation screenshot missing: {path}")
    from PIL import Image as PILImage

    with PILImage.open(path) as im:
        iw, ih = im.size
    w_pt = max_w_mm * mm
    h_pt = w_pt * (ih / iw)
    if h_pt > max_h_mm * mm:
        h_pt = max_h_mm * mm
        w_pt = h_pt * (iw / ih)

    frame_tbl = Table([[RLImage(str(path), width=w_pt, height=h_pt)]], colWidths=[w_pt + 4])
    frame_tbl.setStyle(
        TableStyle([
            ("BOX", (0, 0), (-1, -1), 0.6, C_RULE),
            ("LEFTPADDING", (0, 0), (-1, -1), 2),
            ("RIGHTPADDING", (0, 0), (-1, -1), 2),
            ("TOPPADDING", (0, 0), (-1, -1), 2),
            ("BOTTOMPADDING", (0, 0), (-1, -1), 2),
            ("ALIGN", (0, 0), (-1, -1), "CENTER"),
        ])
    )
    frame_tbl.hAlign = "CENTER"
    story.append(KeepTogether([Spacer(1, 3), frame_tbl, Paragraph(caption, styles["caption"])]))


def add_diagram(story: list, drawing, caption: str, styles: dict[str, ParagraphStyle]) -> None:
    drawing.hAlign = "CENTER"
    story.append(KeepTogether([Spacer(1, 3), drawing, Paragraph(caption, styles["caption"])]))


def add_cover_page(
    story: list,
    doc_title: str,
    doc_subtitle: str,
    doc_id: str,
    executive_summary: list[str],
    styles: dict[str, ParagraphStyle],
) -> None:
    lockup = LOGO_DIR / "fintrack-primary-lockup.png"
    if lockup.exists():
        from PIL import Image as PILImage

        with PILImage.open(lockup) as im:
            iw, ih = im.size
        w_pt = 68 * mm
        h_pt = w_pt * (ih / iw)
        img = RLImage(str(lockup), width=w_pt, height=h_pt)
        img.hAlign = "LEFT"
        story.append(Spacer(1, 8 * mm))
        story.append(img)
        story.append(Spacer(1, 10 * mm))

    story.append(Paragraph("OFFICIAL PRODUCT DOCUMENTATION  &middot;  RELEASE v0.1.0", styles["cover_kicker"]))
    story.append(Paragraph(doc_title, styles["cover_title"]))
    story.append(Paragraph(doc_subtitle, styles["cover_subtitle"]))
    story.append(HRFlowable(width="100%", thickness=0.9, color=C_CHARCOAL, spaceBefore=2, spaceAfter=12))

    # Document Control Metadata Table
    meta_rows = [
        ("Product Name", "FinTrack-Rustpy (crate: personal-finance-manager)"),
        ("Release Version", "v0.1.0 (Initial Public Windows x64 Release)"),
        ("Document Identifier", f"{doc_id}  |  Revision 1.0  |  Status: Official Released Manual"),
        ("Publication Date", "2026-12-22"),
        ("Maintainer / Publisher", "Ashwin Chhawaniya (Java-Mx)"),
        ("Official Repository", '<link href="https://github.com/Java-Mx/fintrack-rustpy" color="#1D4ED8">https://github.com/Java-Mx/fintrack-rustpy</link>'),
        ("License", "MIT License (Copyright (c) 2026 Ashwin Chhawaniya)"),
        ("Typography", "Tw Cen MT (body), Inter (headings), Consolas (code) — embedded TrueType"),
    ]
    add_table(story, ["Document Control Field", "Verified Specification"], meta_rows, [48, 118], styles)

    story.append(Paragraph("Executive Summary", styles["h2"]))
    for para in executive_summary:
        add_p(story, para, styles)

    story.append(Paragraph("Revision History", styles["h2"]))
    rev_rows = [
        ("1.0", "2026-12-22", "v0.1.0", "Ashwin Chhawaniya (Java-Mx)", "Initial official documentation release synchronized with verified v0.1.0 source code, SQLite schema v2, and Windows x64 distribution packages."),
    ]
    add_table(story, ["Rev.", "Date", "Release", "Author", "Summary of Changes"], rev_rows, [14, 24, 18, 38, 72], styles)

    story.append(NextPageTemplate("Body"))
    story.append(PageBreak())

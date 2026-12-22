"""Build all four official FinTrack-Rustpy v0.1.0 editorial PDFs with multi-pass
clickable TOC, PDF outline bookmarks, embedded Garamond/Inter/Consolas fonts,
and automated PDF quality verification."""

from __future__ import annotations

import shutil
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from reportlab.platypus import PageBreak, Paragraph

from pdf_engine import (
    EditorialDocTemplate,
    ROOT,
    add_cover_page,
    add_h1,
    add_p,
    build_styles,
    make_toc,
)
from part_1_to_3 import append_part_1, append_part_2, append_part_3
from part_4_to_6 import append_install_troubleshooting, append_part_4, append_part_5, append_part_6
from part_7_to_10 import append_part_7, append_part_8, append_part_9, append_part_10

OUT_DIR = ROOT / "release" / "v0.1.0" / "Documentation"


def build_pdf(
    filename: str,
    doc_title: str,
    doc_subtitle: str,
    doc_id: str,
    executive_summary: list[str],
    section_builders: list,
) -> Path:
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    out_path = OUT_DIR / filename
    styles = build_styles()

    doc = EditorialDocTemplate(str(out_path), doc_title=doc_title, doc_subtitle=doc_subtitle)
    story: list = []

    add_cover_page(story, doc_title, doc_subtitle, doc_id, executive_summary, styles)

    # Clickable Table of Contents
    story.append(Paragraph("Table of Contents", styles["part_heading"]))
    story.append(make_toc(styles))
    story.append(PageBreak())

    for idx, builder in enumerate(section_builders):
        if idx == 0:
            try:
                builder(story, styles, first_part=True)
            except TypeError:
                builder(story, styles)
        else:
            builder(story, styles)

    doc.multiBuild(story)
    print(f"[BUILT] {out_path.name}  ({out_path.stat().st_size:,} bytes)")
    return out_path


def main() -> None:
    exec_master = [
        "<b>FinTrack-Rustpy</b> is an offline-first personal finance manager written in Rust using Ratatui, Crossterm, and an embedded SQLite 3 ledger. It exists to give individual users fast, deterministic, locally controlled visibility into monthly income, expenses, personal loans, borrowings, repayments, shared contributions, and month-end balance reconciliations—without cloud subscriptions, network connections, or floating-point rounding drift.",
        "This official product manual covers version <b>v0.1.0</b> on Windows 10 and Windows 11 (x64). It serves first-time installers, daily operators, troubleshooters, and Rust developers alike, documenting verified application behaviour, exact accounting formulas, real error messages, local security boundaries (including plaintext storage at rest in v0.1.0), and reproducible build and release workflows.",
    ]

    master_pdf = build_pdf(
        filename="FinTrack-v0.1.0-Official-Documentation.pdf",
        doc_title="FinTrack-Rustpy",
        doc_subtitle="Official Product Documentation, User Manual & Technical Reference",
        doc_id="FT-DOC-MASTER-0.1.0",
        executive_summary=exec_master,
        section_builders=[
            append_part_1,
            append_part_2,
            append_part_3,
            append_part_4,
            append_part_5,
            append_part_6,
            append_part_7,
            append_part_8,
            append_part_9,
            append_part_10,
        ],
    )

    # Keep FinTrack-v0.1.0-Documentation.pdf synchronized with the official master PDF for installer references
    compat_pdf = OUT_DIR / "FinTrack-v0.1.0-Documentation.pdf"
    shutil.copy2(master_pdf, compat_pdf)

    build_pdf(
        filename="FinTrack-v0.1.0-Installation-Guide.pdf",
        doc_title="FinTrack-Rustpy — Installation Guide",
        doc_subtitle="Windows x64 Deployment, Integrity Verification, First Launch & Safe Removal",
        doc_id="FT-DOC-INSTALL-0.1.0",
        executive_summary=[
            "This standalone guide provides complete, verified instructions for installing, verifying, upgrading, and safely uninstalling FinTrack-Rustpy v0.1.0 on Windows 10 and Windows 11 (x64) via the Per-User EXE Installer, MSIX package, Portable ZIP edition, and WinGet.",
            "It also includes installation-specific troubleshooting and explains how program binaries (%LOCALAPPDATA%\\Programs\\FinTrack) remain strictly separated from your local SQLite financial ledger (%APPDATA%\\PersonalFinanceManager\\PersonalFinanceManager\\data).",
        ],
        section_builders=[
            append_part_1,
            append_install_troubleshooting,
            append_part_7,
            append_part_10,
        ],
    )

    build_pdf(
        filename="FinTrack-v0.1.0-Troubleshooting-Guide.pdf",
        doc_title="FinTrack-Rustpy — Troubleshooting Guide",
        doc_subtitle="Diagnostics, Recovery Procedures, FAQ & Source-Verified Error Reference",
        doc_id="FT-DOC-TROUBLESHOOT-0.1.0",
        executive_summary=[
            "This supplementary operational handbook provides structured diagnostics, safe recovery procedures, and escalation guidance for installation, startup, keyboard navigation, transactions, contributions, debtors, SQLite database health, display rendering, updates, and uninstallation.",
            "Every error message in the reference table is verified directly against the v0.1.0 Rust source code. Routine database deletion is never recommended; all recovery steps prioritize preserving local financial integrity.",
        ],
        section_builders=[
            append_part_4,
            append_part_5,
            append_part_10,
        ],
    )

    build_pdf(
        filename="FinTrack-v0.1.0-Developer-Reference.pdf",
        doc_title="FinTrack-Rustpy — Developer Reference",
        doc_subtitle="System Architecture, SQLite v2 Schema, Build Pipeline & Windows Packaging",
        doc_id="FT-DOC-DEV-0.1.0",
        executive_summary=[
            "This technical reference documents the internal Rust architecture of FinTrack-Rustpy v0.1.0, including its four-layer design, Crossterm/Ratatui event loop and modal priority gate, 11-table SQLite v2 schema, checked integer arithmetic, backup/restore implementation, and reproducible Windows packaging pipeline.",
            "It is intended for developers, code reviewers, security auditors, and release maintainers building, testing, signing, and distributing FinTrack-Rustpy.",
        ],
        section_builders=[
            append_part_8,
            append_part_9,
            append_part_7,
            append_part_10,
        ],
    )

    print("All four official FinTrack-Rustpy v0.1.0 PDFs generated cleanly in:", OUT_DIR)


if __name__ == "__main__":
    main()

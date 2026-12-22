Fintrack v0.1.0 — Portable Edition (Windows x64)
================================================

Running Without Installation
----------------------------
1. Extract the Fintrack folder from this ZIP archive to any writable location.
2. Open the Fintrack folder and run Fintrack.exe (or run it from Windows Terminal / PowerShell).
3. No administrator privileges, registry modifications, or Windows services are required.

Where Your Financial Data Is Stored
-----------------------------------
* Default mode (running Fintrack.exe directly):
  Uses your standard Windows user data folder so installed and portable copies
  never lose your ledger:
    %APPDATA%\PersonalFinanceManager\PersonalFinanceManager\data\finance.sqlite3

* Self-contained folder mode (running Fintrack-Portable-LocalData.bat):
  Sets FINTRACK_DATA_DIR to the "data\" folder inside this Fintrack folder so
  your SQLite database, backups, and CSV exports stay self-contained.

* Check active path anytime:
    Fintrack.exe --print-data-dir

Folder Contents (Ordered: Applications -> PDFs -> .txt)
-------------------------------------------------------
* Fintrack.exe                         Native Windows x64 application executable
* Fintrack-Portable-LocalData.bat      Optional launcher storing data in .\data\
* Manual - Official Documentation.pdf  Complete 10-part Official Product Manual
* Manual - Installation Guide.pdf      Windows Deployment & Setup Guide
* Manual - Troubleshooting Guide.pdf   Troubleshooting Handbook & Error Reference
* Manual - Developer Reference.pdf     Architecture & Build Reference
* Readme - Portable Usage.txt          This guide
* Readme - Installation Guide.txt      Plain-text installation instructions
* Readme - Backup and Restore.txt      Backup, restore, and recovery instructions
* Readme - License.txt                 MIT License
* Readme - Acknowledgments.txt         Third-party attributions

Verify Integrity
----------------
Compare the SHA-256 hash of the ZIP archive against FinTrack-v0.1.0-SHA256SUMS.txt:
  Get-FileHash .\FinTrack-v0.1.0-Windows-x64-Portable.zip -Algorithm SHA256

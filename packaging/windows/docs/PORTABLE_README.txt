FinTrack-Rustpy v0.1.0 — Portable Edition (Windows x64)
=======================================================

Running Without Installation
----------------------------
1. Extract this ZIP archive to any writable folder.
2. Double-click FinTrack.exe (or run it from Windows Terminal / PowerShell).
3. No administrator privileges, registry modifications, or Windows services are required.

Where Your Financial Data Is Stored
-----------------------------------
* Default mode (running FinTrack.exe directly):
  Uses your standard Windows user data folder so installed and portable copies
  never lose your ledger:
    %APPDATA%\PersonalFinanceManager\PersonalFinanceManager\data\finance.sqlite3

* Self-contained folder mode (running Launch-Portable-LocalData.bat):
  Sets FINTRACK_DATA_DIR to the "data\" folder right next to FinTrack.exe so
  your SQLite database, backups, and CSV exports stay inside this portable folder.

* Check active path anytime:
    FinTrack.exe --print-data-dir

Contents
--------
* FinTrack.exe                   Native Windows x64 application executable
* Launch-Portable-LocalData.bat  Optional launcher storing data in .\data\
* assets\                        Official FinTrack Midnight branding assets
* documentation\                 Full User Manual PDF & guides
* licenses\                      MIT License and third-party acknowledgements

Verify Integrity
----------------
Compare the SHA-256 hash of the ZIP archive against FinTrack-v0.1.0-SHA256SUMS.txt:
  Get-FileHash .\FinTrack-v0.1.0-Windows-x64-Portable.zip -Algorithm SHA256

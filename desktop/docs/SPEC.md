# QuietDLP Windows specification

## Problem and solution
Bring the existing downloader to Windows 10 21H2+ and Windows 11 x64 as an installable, offline-capable application. Keep English default, Spanish optional, no accounts, advertisements or telemetry. Cover the Android functions that apply to desktop plus the explicitly planned Windows integration.

## Implementation decisions
Three modules: portable domain, engine/data orchestration, and desktop shell. Domain transforms validated descriptions into options and display data; engine owns processes, temporary files, persistence and publication; shell adapts commands/events to the local interface. Imported descriptions never confer file access. Process trees belong to kill-on-close jobs before engine code starts.

## Testing decisions
Public domain transformations with Android-derived JSON vectors; engine with generated media, isolated stores and an executable fixture; UI logic through Node and an actual isolated application. Release acceptance requires all milestone criteria, not compilation alone. No real browser profiles or user files. The acceptance seams are already specified by the approved milestone plan; no extra approval round is required.

## Histories and observable acceptance
| ID | Story | Acceptance |
|---|---|---|
| W01 | As a user I paste/drop/pass a link to download video, audio or a gallery | Validated web link produces selected output with progress and persisted history; invalid schemes rejected |
| W02 | I select quality and audio format in Simple or Advanced mode | Same supported formats, bitrate tiers and options as Android; argument-vector tests |
| W03 | I manage groups, up to eight simultaneous downloads and resumable work | Pause/resume/cancel/retry retain options; no orphan child processes or overwritten output |
| W04 | I save to my selected media folders | Known-folder defaults; unique publication on collisions; unknown disk space handled explicitly |
| W05 | I choose list entries, subtitles, trimming, cover, tags and chapters | Real engine commands produce selected outputs; safe filename templates |
| W06 | I convert media or assemble photos with audio | Formats, trim preview and canvas rules match the domain vectors and real ffmpeg outputs |
| W07 | I follow pages while the app is open or in the tray | Durable pending/seen state; 501+ entries retained with notice; interrupted writes recover |
| W08 | I use protected sessions and site keys | Synthetic cookies preserve domain and DPAPI round trip; export/diagnostic omit secrets |
| W09 | I search and act on history | Thousands of rows virtualized; open/reveal/copy/trash only locally recorded outputs |
| W10 | I adjust the app in tabbed settings with bilingual search | One registry feeds controls and index, navigation highlights selected setting |
| W11 | I choose palettes, language and the system mode | Six common palettes; custom editor; contrast tests; EN/ES parity and immediate application |
| W12 | I export/import a settings profile | Format 1, 8 MB bound, preview/confirmation, omissions counted, no secrets or machine paths |
| W13 | I get updates with visible operation status | Desktop release filtering; hash/signature verification; 20-second root notice, manual flow remains available |
| W14 | I read Features, release notes and send feedback | Safe formatted notes; real feature list; bounded issue URL and minimal copied diagnostic |
| W15 | I use desktop integrations without surprises | Single instance and protocol validation; optional tray/notifications; explicit opt-in autostart; metered connection policy |
| W16 | I install, update and uninstall safely | Per-user installer tested in isolated location; old data retained; publication dry run rejects wrong tags/latest |
| W17 | I operate with keyboard, scaling and assistive technology | Logical focus, labeled controls, 200% scale and forced colors; Narrator checked before candidate closure |
| W18 | I send a link from my phone to download it on my PC | An explicitly paired phone sends a signed link request. Windows uses its own queue, download settings and destination, asks before contacting private addresses, and returns status without exposing file paths. Retry returns the original receipt. [Windows and Android contract](PHONE-LINK.md) |

## Out of scope
ARM64, portable distribution, browser extension, real production signatures and publication. Deep screen-reader audit and an app-specific reduced-animation preference follow the existing deferral; respect OS reduced motion now. Payments, cloud hosting and accounts do not apply.

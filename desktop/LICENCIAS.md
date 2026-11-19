# Dependencies and distribution gate

Inspected 2026-11-16. The application inherits GPL-3.0 from the repository. Independent engines are separate programs; this does not remove their distribution obligations. No production release is authorized here.

| Component | Version / origin | License evidence | Usage and status |
|---|---|---|---|
| Rust domain/application | 0.1.0 | repository LICENSE | Original desktop implementation based on the same application's Android behavior |
| Tauri / build / CLI | 2.12.5 / 2.7.4 / 2.12.4 | [official MIT license](https://github.com/tauri-apps/tauri/blob/dev/LICENSE-MIT), published Cargo manifests | Local WebView shell; direct versions match the existing family setup |
| Tauri dialog / updater | 2.8.4 / 2.14.1 | MIT OR Apache-2.0 in fetched published manifests | Local dialogs; signed updater mechanism. No real signing key loaded |
| Tauri single instance | =2.5.5 | Apache-2.0 OR MIT in the verified published package | Approved by Claude 2026-11-16 17:40; `.crate` SHA-256 `726b6da0dd5bd1344f84f4108a622c07d01923baacb5c803a605189672c5352f` checked before integration. Native IPC names separate test data from production; no deep-link plugin feature enabled |
| WebView2 loader (native helper) | 1.0.3800.47 x64, from locked webview2-com-sys 0.39.1 | Valid Microsoft Authenticode signature on the local DLL. The [SDK license for this version](https://www.nuget.org/packages/Microsoft.Web.WebView2/1.0.3800.47/License) is checked into `docs/licenses/webview2-sdk-1.0.3800.47.txt` and mapped into the installer resources | 160880 bytes, SHA-256 `86545b66cdb0603bc26b626fb9ad610cb6e71f28d468f5ea66df23b03dda96d5`. The [locked wrapper's preparation code](https://raw.githubusercontent.com/wravery/webview2-rs/edc2caf886175ccaebe86078c9cfe1ae2a187328/crates/update-bindings/src/main.rs) copies this architecture's loader from the matching SDK. Direct byte comparison with the SDK package and verification of the notice in the final installer are pending |
| serde / serde_json | 1.0.229 / 1.0.154 | MIT OR Apache-2.0, published manifests | Versioned domain data |
| tokio | 1.54.1 | MIT, published manifest | Process, channels, I/O, scheduling |
| windows | 0.62.2 | MIT OR Apache-2.0, published manifest | Job Objects, DPAPI, shell integration; read-only connectivity/cost and balanced WinRT initialization (Networking_Connectivity, Win32_System_WinRT); local OS-version read (System_Profile); local English subtitle-language names (Win32_Globalization) |
| sha2 | 0.10.9 | MIT OR Apache-2.0, published manifest | Published checksum verification; no homemade cryptography |
| reqwest | =0.13.5 | MIT OR Apache-2.0, checksum-verified published manifest | Explicit Windows HTTPS transport; approved by Claude 2026-11-18 23:40. Existing locked package, `rustls-no-provider`, no cookie store. Cached archive SHA-256 `16a1cfa75cc186dd73d5818e510e042e40927bccc9c236b061cea97e1eb08029` |
| rustls | =0.23.46 | Apache-2.0 OR ISC OR MIT, checksum-verified published manifest and included texts | Approved direct dependency, default features disabled and ring selected per client, never installed globally. Existing locked package; cached archive SHA-256 `48e13bd8c0e9365c43cfa5c9e8f9ad49d3c8444926c9aac819e0e4dc503c8fdf` |
| rustls-platform-verifier | =0.7.1 | MIT OR Apache-2.0, checksum-verified published manifest and included texts | Existing locked platform verifier uses Windows trust, without installing roots or weakening validation. Extra synthetic trust exists only inside tests. Cached archive SHA-256 `1167586491e2b18b8bfbb293e8180ec17c201c4f076d7cb3070ca964e7598f98` |
| url / regex | 2.5.8 / 1.13.1 | MIT OR Apache-2.0, published manifests | Validated web inputs, portable pattern rules |
| unicode-normalization | =0.1.26 | (MIT OR Apache-2.0) AND Unicode-3.0, verified published crate and included license files | Approved by Claude 2026-11-16 17:40 for pure NFD settings search. Published API checksum and local archive SHA-256 matched `75cd3fb03d5288b3ba9a1ee103ac7e9cbb59f0b03d64f8ddfcc04dd42758a85d` before fixing the dependency. Unicode-3.0 text included in generated notices; existing tinyvec reused, no other package added |
| media download engine | official 2026.10.26 release | [Source Unlicense and GPLv3+ for the bundled executable](https://github.com/yt-dlp/yt-dlp/blob/2026.10.26/README.md#licensing). Pinned source and third-party notices are in the installer recipe | Executed after published SHA2-256SUMS verification. Review of the corresponding source for the bundled executable is pending |
| media processing/probe | official GyanD/codexffmpeg 9.0.2 essentials release | GPL build. The notice from the verified release archive is in the installer recipe | Archive SHA-256 checked against the official release asset digest. Review of corresponding source and embedded libraries is pending |
| gallery engine | official Codeberg release v1.32.20, linked from GitHub | [GPL-2.0 source license](https://codeberg.org/mikf/gallery-dl/src/tag/v1.32.20/LICENSE), included in the installer recipe | Published SHA256SUMS verified before execution. Full embedded-library notices still need review |
| JavaScript runtime | QuickJS-NG 0.18.0 official x64 release | [MIT license at the pinned tag](https://github.com/quickjs-ng/quickjs/blob/v0.18.0/LICENSE), included in the installer recipe | Published hash verified before execution. Live challenge solve observed, small standalone executable recommended. Installed Node compared, not redistributed |

## Verified binary archive hashes

- Download engine executable: `f5389d3698ecde4ef06f4e6b1ce0294fe9ac1396228c8990b8d3416d6d177a7d`, 23,575,744 bytes, matched the release's SHA2-256SUMS before running.
- Processing essentials 7z: `4705843ccaaf54257c16ad90f3e952ece33c17df964ecf7bfdbb0f49c7171077`, 35,430,500 bytes, matched the official asset's sha256 digest before extraction.
- Original generated clip is test data authored for the verification, not redistributed third-party media. The generator and hash are recorded in V1 evidence.
- Gallery executable: `e14e498e0d95a216b3019b4f899d813ebb322868052f4f0ecfa3a0600deb84b0`, 22,639,307 bytes, matched the official Codeberg release's SHA256SUMS before execution. GitHub's release explicitly links to this new official distribution site.
- QuickJS-NG executable: `ff03398d74ea6e6bd3a8e58058f7003225abcac229d7d57775b7aaae812a49c7`, 1,873,152 bytes, matched the official GitHub release asset digest. Synthetic calculation and live engine challenge path executed.

## Transitives

`docs/evidence/crate-licenses.json` and `AVISOS-DE-TERCEROS.md` are generated from the lockfile and fetched manifests, with archive checksums. Metadata for non-fetched platform packages remains explicitly unverified. Their presence in a lockfile is not evidence that the Windows executable distributes them. M8 must review the actual Windows dependency graph and include full applicable license texts before distribution.

## Open gates

Windows-specific evidence (2026-11-17): `AVISOS-RUST-WINDOWS.md` and `docs/evidence/windows-license-files.json` cover the declared GNU Windows normal/build graph (274 registry packages). Every cached archive was independently matched against Cargo.lock; notice texts missing from six packages were supplemented from pinned official revisions or the official license text named in source. Provenance is explicit in `spec/notice-sources.json`. This does not establish complete redistribution compliance, binary linkage or coverage of native embedded components. See `docs/evidence/M8-AVISOS-WINDOWS.md`; all final release gates remain open.

V5 and full binary notices are not complete. V3 recommends a verified runtime with explicit limits; broader site coverage is still a QA gate. Gallery standalone packaging is verified; its embedded-library notices are not complete. No installer from this stage is a public distributable candidate. New direct dependencies beyond those planned require a proposal to Claude; retrieving transitives of planned features is recorded in the lockfile.

# Security checks for DragCord 1.0.5

Checks run on 2 December 2026 for the [v1.0.5 release](https://github.com/Fawzyy34/DragCord/releases/tag/v1.0.5).

| Check | Result |
| --- | --- |
| Release integrity | Installer, portable ZIP and source ZIP matched the SHA-256 manifest verified with the project Minisign key. |
| Local antivirus | ClamAV 1.5.5 with daily definitions 28199 reported zero detections in the installer, the portable ZIP and the executable extracted from it. |
| VirusTotal | A hash lookup found no report for the v1.0.5 installer or portable ZIP at the time of this check. |
| Windows signing | Windows reported `NotSigned` for the installer. The separately signed manifest is available for [download verification](../SECURITY.md#verifying-a-download). |
| Secrets | Gitleaks flagged 8 generic matches across 1,539 public commits. Review traced them to test fixtures, lockfile package names and a codec constant. |
| Rust dependencies | OSV-Scanner flagged advisories for 23 package versions in the workspace lockfile, including dependencies outside the default Windows build. The Windows dependency tree contained 10 of those flagged package versions. Applicability to the shipped binary and remediation need individual review. |

Antivirus results cover the checked bytes and definition set. GitHub's [code scanning](https://github.com/Fawzyy34/DragCord/security/code-scanning) and [dependency alerts](https://github.com/Fawzyy34/DragCord/security/dependabot) track separate findings. The [initial CodeQL run](https://github.com/Fawzyy34/DragCord/actions/runs/46966708551) completed across all five jobs. At the final review on 3 December 2026, GitHub listed 71 open alerts, including 45 critical, 24 high and 2 medium. All 45 critical alerts came from the Rust hard-coded cryptographic value rule. These are scanner classifications pending individual review of applicability and impact. See the [native source notes](enhanced-native-source.md) for the pinned prebuilt WebRTC library and the limits of its build verification.

The earlier [v1.0.4 installer report](https://www.virustotal.com/gui/file/539dc9a2b3a2d9d1df8129c446de994ffe90dcfc374a6095942e5af76de64ea2) returned zero malicious and zero suspicious results, with 65 engines reporting undetected and 4 reporting an unsupported file type.

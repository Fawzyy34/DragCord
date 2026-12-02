# Security policy

## Reporting a vulnerability

[Report a vulnerability privately on GitHub](https://github.com/Fawzyy34/DragCord/security/advisories/new). Include the affected version, what you observed, the impact and enough context to investigate safely. Remove Discord tokens, credentials and private messages before submitting. Use [Issues](https://github.com/Fawzyy34/DragCord/issues) for ordinary bugs.

The latest stable release is the primary version for investigation and fixes. Reports for earlier builds are welcome when they help identify affected versions.

## Verifying a download

Download DragCord from [GitHub Releases](https://github.com/Fawzyy34/DragCord/releases). Each signed stable release includes its corresponding source snapshot, SHA-256 manifest and Minisign signature.

1. Save the release's `SHA256SUMS.txt` and `SHA256SUMS.txt.minisig` together. Obtain the project [public key](packaging/keys/dragcord.pub) from this repository and verify the manifest.

   ```powershell
   minisign -Vm SHA256SUMS.txt -p dragcord.pub
   ```

2. Check that the signed comment names the release tag. The comment format is `yapfast <tag> SHA256SUMS.txt`.
3. Compare the SHA-256 of your download with its entry in the verified manifest. For example, for the 1.0.5 installer:

   ```powershell
   Get-FileHash .\DragCord-1.0.5-windows-x64-setup.exe -Algorithm SHA256
   ```

The project's Minisign key authenticates the manifest. Windows Authenticode uses a separate signing mechanism. See the [security checks](docs/security-checks.md) for the observed results and coverage for v1.0.5.

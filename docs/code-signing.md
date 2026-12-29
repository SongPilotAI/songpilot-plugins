# Code Signing & Notarization

The release workflow in `.github/workflows/release.yml` automatically signs and notarizes macOS and Windows release artifacts whenever the corresponding repository secrets are configured in GitHub (`Settings > Secrets and variables > Actions`). When those secrets are absent, CI falls back cleanly to ad-hoc macOS signing and unsigned Windows builds so tagged releases never fail.

## macOS (Developer ID + Notarization)

Configure all 6 secrets to ship Gatekeeper-clean `.clap`, `.vst3`, `.component` (AUv2), and `SongPilot Audio Manager.app` bundles:

| Secret | Description |
| --- | --- |
| `APPLE_DEVELOPER_ID_CERT_B64` | Base64-encoded `.p12` export of your **Developer ID Application** certificate and private key (`base64 -i cert.p12 \| tr -d '\n'`). |
| `APPLE_DEVELOPER_ID_CERT_PASSWORD` | Password protecting the `.p12` export. |
| `APPLE_SIGNING_IDENTITY` | Exact certificate common name, for example `Developer ID Application: Your Company Name (TEAMID1234)`. |
| `APPLE_ID` | Apple ID email used with `xcrun notarytool`. |
| `APPLE_TEAM_ID` | 10-character Apple Developer Team ID. |
| `APPLE_APP_SPECIFIC_PASSWORD` | App-specific password generated at `appleid.apple.com` for `notarytool`. |

What CI does when the secrets are present:
1. Imports the `.p12` into a temporary build keychain (`build-signing.keychain-db`).
2. Signs all `.clap`, `.vst3`, `.component`, and `SongPilot Audio Manager.app` bundles with `--force --deep --options runtime --timestamp`.
3. Submits both `songpilot-audio-manager-<ver>-macos-universal.zip` and `songpilot-plugins-<ver>-macos-universal.zip` to `xcrun notarytool submit --wait`.
4. Staples the notarization ticket onto `SongPilot Audio Manager.app` and rebuilds its zip.
5. Deletes the temporary keychain and `.p12` in an `if: always()` cleanup step.

## Windows (Authenticode)

Configure both secrets to sign all Windows `.clap`, `.vst3`, and `songpilot-audio-manager.exe` binaries with SHA-256 RFC 3161 timestamps:

| Secret | Description |
| --- | --- |
| `WINDOWS_CERT_PFX_B64` | Base64-encoded `.pfx` Authenticode code-signing certificate (`[Convert]::ToBase64String([IO.File]::ReadAllBytes("cert.pfx"))`). |
| `WINDOWS_CERT_PASSWORD` | Password protecting the `.pfx` file. |

What CI does when the secrets are present:
1. Decodes the `.pfx` to `$env:TEMP\sp-sign.pfx`.
2. Locates `signtool.exe` under `C:\Program Files (x86)\Windows Kits\10\bin`.
3. Signs every `.clap`, `.vst3`, and `.exe` with `/fd SHA256 /tr http://timestamp.digicert.com /td SHA256`.
4. Deletes `$env:TEMP\sp-sign.pfx` in a `finally` block.

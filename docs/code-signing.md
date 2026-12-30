# Code Signing & Notarization

Official SongPilot Audio releases ship unsigned (ad-hoc signed on macOS, not notarized; unsigned on Windows) alongside `SHA256SUMS` and `SHA256SUMS.txt`.

The signing steps in `.github/workflows/release.yml` remain dormant and skip cleanly whenever repository secrets are absent, so tagged releases never fail. They are kept only for forks or future self-hosted builds that choose to supply credentials in GitHub (`Settings > Secrets and variables > Actions`).

Every tagged release publishes both `SHA256SUMS` and `SHA256SUMS.txt` alongside `manifest.json`.

## macOS (Developer ID + Notarization)

Configure all 6 secrets to ship Gatekeeper-clean `.clap`, `.vst3`, `.component` (AUv2), and `SongPilot Audio Manager.app` bundles:

| Secret | Description |
| --- | --- |
| `APPLE_DEVELOPER_ID_CERT_B64` | Base64-encoded `.p12` export of your **Developer ID Application** certificate and private key (`base64 -w0 cert.p12` on Linux or `base64 -i cert.p12 \| tr -d '\n'` on macOS). |
| `APPLE_DEVELOPER_ID_CERT_PASSWORD` | Password protecting the `.p12` export. |
| `APPLE_SIGNING_IDENTITY` | Exact certificate common name, for example `Developer ID Application: Your Company Name (TEAMID1234)`. |
| `APPLE_ID` | Apple ID email used with `xcrun notarytool`. |
| `APPLE_TEAM_ID` | 10-character Apple Developer Team ID. |
| `APPLE_APP_SPECIFIC_PASSWORD` | App-specific password generated at `appleid.apple.com` for `notarytool`. |

Generating a CSR without a Mac (using OpenSSL on Linux):

```bash
openssl genrsa -out dev-id.key 2048
openssl req -new -key dev-id.key -subj "/emailAddress=you@songpilot.ai/CN=SongPilot/C=US" -out dev-id.csr
# Upload dev-id.csr at developer.apple.com -> Certificates -> Developer ID Application, download developerID_application.cer
openssl x509 -inform DER -in developerID_application.cer -out dev-id.pem
openssl pkcs12 -export -inkey dev-id.key -in dev-id.pem -out cert.p12
base64 -w0 cert.p12
```

What CI does when the secrets are present:
1. Imports the `.p12` into a temporary build keychain (`build-signing.keychain-db`).
2. Signs all `.clap`, `.vst3`, `.component`, and `SongPilot Audio Manager.app` bundles with `--force --deep --options runtime --timestamp`, then verifies each bundle with `codesign --verify --deep --strict`.
3. Archives with `ditto -c -k --sequesterRsrc` to preserve macOS bundle metadata.
4. Submits both `songpilot-audio-manager-<ver>-macos-universal.zip` and `songpilot-plugins-<ver>-macos-universal.zip` to `xcrun notarytool submit --wait --output-format json`, prints the notary log and fails the job if status is not `Accepted`.
5. Runs `xcrun stapler staple` and `xcrun stapler validate` on `SongPilot Audio Manager.app` and every `.clap`, `.vst3`, and `.component` bundle, then rebuilds both archives with `ditto`.
6. Deletes the temporary keychain and `.p12` in an `if: always()` cleanup step.

## Windows (Azure Artifact Signing, recommended)

Configure all 6 secrets to sign all Windows `.clap`, `.vst3`, and `songpilot-audio-manager.exe` binaries via cloud HSM using GitHub OIDC (`id-token: write`, no long-lived private keys or USB tokens):

| Secret | Description |
| --- | --- |
| `AZURE_CLIENT_ID` | App registration (Entra ID) client ID federated with this GitHub repo. |
| `AZURE_TENANT_ID` | Microsoft Entra tenant ID. |
| `AZURE_SUBSCRIPTION_ID` | Paid Azure subscription ID (Pay-As-You-Go or EA; free/trial subscriptions are not eligible). |
| `AZURE_SIGNING_ENDPOINT` | Regional Artifact Signing endpoint, for example `https://eus.codesigning.azure.net/`. |
| `AZURE_SIGNING_ACCOUNT` | Artifact Signing account name. |
| `AZURE_SIGNING_PROFILE` | Public Trust certificate profile name (the service principal needs the `Artifact Signing Certificate Profile Signer` role on this profile). |

What CI does when the Azure secrets are present:
1. Stages all `.clap`, `.vst3`, and `songpilot-audio-manager-<ver>-windows-x86_64.exe` files under `dist/`.
2. Authenticates via `azure/login@v2` using OIDC.
3. Signs every `.exe`, `.clap`, and `.vst3` binary via `azure/artifact-signing-action@v2` with SHA-256 and `http://timestamp.acs.microsoft.com`.
4. Verifies `Get-AuthenticodeSignature` returns `Valid` for every binary before zipping the release archives.

## Windows (PFX Fallback)

If `AZURE_*` secrets are not configured, CI falls back to traditional `signtool.exe` PFX signing when both secrets below are set:

| Secret | Description |
| --- | --- |
| `WINDOWS_CERT_PFX_B64` | Base64-encoded `.pfx` Authenticode code-signing certificate. |
| `WINDOWS_CERT_PASSWORD` | Password protecting the `.pfx` file. |

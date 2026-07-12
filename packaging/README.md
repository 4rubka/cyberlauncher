# Packaging CyberLauncher

This folder holds everything needed to ship CyberLauncher to users.
End‑user instructions live in [`INSTALL.md`](./INSTALL.md); this file is for **you**
(the maintainer) — how the packages are produced and published.

## What gets built

`npm run tauri build` produces, per platform:

| Platform | Artifacts | Where |
|----------|-----------|-------|
| Linux    | `.deb`, `.rpm`, `.AppImage` | `src-tauri/target/release/bundle/{deb,rpm,appimage}/` |
| Windows  | `.exe` (NSIS), `.msi` (WiX) | built in CI on a Windows runner (see below) |
| macOS    | `.dmg`, `.app` | built in CI on a macOS runner |

Every package embeds:
- the launcher binary,
- **`src-tauri/resources/cyberclient.jar`** (the CyberClient mod the launcher force‑loads),
- the `.desktop` entry + icons.

### Updating the bundled CyberClient jar
When you rebuild the mod, refresh the jar the launcher ships, then rebuild the launcher:

```bash
cp "../CyberClient/build/libs/cyberclient-1.0.0.jar" src-tauri/resources/cyberclient.jar
npm run tauri build
```

The jar is ~110 MB, so in git it should be tracked with **Git LFS**:

```bash
git lfs install
git lfs track "src-tauri/resources/*.jar"
git add .gitattributes src-tauri/resources/cyberclient.jar
```

## Windows `.exe` — why it's built in CI, not here

Tauri **cannot reliably cross‑compile to Windows from Linux**: the Windows build needs
the `windows` crate's MSVC bindings, the WebView2 headers, and the NSIS/WiX bundlers,
none of which run cleanly under Linux. The supported path — used by essentially every
Tauri app — is a Windows CI runner.

[`.github/workflows/build.yml`](../.github/workflows/build.yml) does exactly this: push a
version tag and it builds the Windows `.exe`/`.msi` **and** the Linux packages, then
attaches them to a draft GitHub Release:

```bash
git tag v0.5.0
git push origin v0.5.0
```

No secrets are required beyond the automatic `GITHUB_TOKEN`. If you later want the
installers code‑signed, add signing certs as repo secrets and wire them into the action.

(If you specifically need to produce the `.exe` on your own machine, do it on an actual
Windows box: install Rust + Node + the WebView2 SDK, `npm ci`, then `npm run tauri build`.)

## Publishing to the AUR

[`aur/PKGBUILD`](./aur/PKGBUILD) is a `-bin` package that installs the `.deb`'s payload.
To publish `cyberlauncher-bin`:

1. Cut a GitHub Release (the CI workflow does this) so the `.deb` has a stable URL.
2. In `aur/PKGBUILD`, set `url=` to your repo and replace the `sha256sums=('SKIP')` with
   the real checksum: `updpkgsums`.
3. Push to the AUR (needs your own AUR account + SSH key):
   ```bash
   git clone ssh://aur@aur.archlinux.org/cyberlauncher-bin.git
   cp aur/PKGBUILD cyberlauncher-bin/
   cd cyberlauncher-bin
   makepkg --printsrcinfo > .SRCINFO
   git add PKGBUILD .SRCINFO && git commit -m "cyberlauncher-bin 0.5.0" && git push
   ```

To test the PKGBUILD locally before publishing: `cd aur && makepkg -si`.

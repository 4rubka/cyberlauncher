# Installing CyberLauncher

CyberLauncher is a standalone desktop app that downloads Minecraft, a Java runtime and
Fabric for you, then launches the game with **CyberClient** already installed. You do not
need PrismLauncher, a separate Minecraft install, or to add any mods by hand.

Pick your operating system below.

---

## 🪟 Windows

1. Download **`CyberLauncher_0.5.0_x64-setup.exe`** (or the `.msi`) from the
   [Releases page](https://github.com/_4rubka_/cyberlauncher/releases/latest).
2. Double‑click it and follow the installer.
   - If Windows SmartScreen shows *"Windows protected your PC"*, click **More info → Run anyway**
     (this appears for any app that isn't code‑signed).
3. Launch **CyberLauncher** from the Start menu.

> The first launch downloads Minecraft and a Java runtime, so give it a minute on first run.
> The WebView2 runtime it needs is already part of Windows 10/11.

---

## 🍎 macOS

1. Download the `.dmg` for your Mac from the
   [Releases page](https://github.com/_4rubka_/cyberlauncher/releases/latest):
   - **Apple Silicon (M1/M2/M3/M4):** `CyberLauncher_0.5.0_aarch64.dmg`
   - **Intel Macs:** `CyberLauncher_0.5.0_x64.dmg`
2. Open the `.dmg` and drag **CyberLauncher** into **Applications**.
3. First launch: right‑click the app → **Open** → **Open** (this is needed once because the
   app isn't notarized; afterwards it opens normally).

> If macOS says *"CyberLauncher is damaged"*, run once in Terminal:
> `xattr -cr /Applications/CyberLauncher.app` — that clears the quarantine flag Gatekeeper
> adds to un‑notarized downloads.

---

## 🐧 Arch Linux / Manjaro (AUR)

```bash
# with an AUR helper (yay, paru, …)
yay -S cyberlauncher-bin

# …or manually
git clone https://aur.archlinux.org/cyberlauncher-bin.git
cd cyberlauncher-bin
makepkg -si
```

Then start it from your app menu, or run `cyberlauncher` in a terminal.

---

## 🐧 Debian / Ubuntu / Linux Mint (.deb)

```bash
# download CyberLauncher_0.5.0_amd64.deb from the Releases page, then:
sudo apt install ./CyberLauncher_0.5.0_amd64.deb
```

`apt` pulls in the dependencies (WebKitGTK etc.) automatically. Launch **CyberLauncher**
from your app menu afterwards.

To remove it later: `sudo apt remove cyberlauncher`.

---

## 🐧 Fedora / openSUSE (.rpm)

```bash
sudo dnf install ./CyberLauncher-0.5.0-1.x86_64.rpm     # Fedora
sudo zypper install ./CyberLauncher-0.5.0-1.x86_64.rpm  # openSUSE
```

---

## 🐧 Any Linux (AppImage — no install)

1. Download **`CyberLauncher_0.5.0_amd64.AppImage`**.
2. Make it executable and run it:
   ```bash
   chmod +x CyberLauncher_0.5.0_amd64.AppImage
   ./CyberLauncher_0.5.0_amd64.AppImage
   ```

---

## First run

1. Sign in with your Microsoft (Minecraft) account.
2. Press **LAUNCH CYBERCLIENT**.
3. The launcher downloads Minecraft **26.1.2**, Fabric and Java, installs CyberClient,
   and starts the game. Later launches are fast because everything is cached.

Want extra Fabric mods alongside CyberClient? Open **Manage Mods** — search Modrinth by
name and install, drop in your own `.jar`, or open the mods folder directly.

---

_CyberLauncher — Cyberpunk Edgerunners Edition · by _4rubka_

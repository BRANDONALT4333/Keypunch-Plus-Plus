<div align="center">
  <img width="220" alt="Keypunch++ Logo" src="https://github.com/user-attachments/assets/09a3843b-e9aa-469b-868b-44fc424e7cce" />

  # Keypunch++

  Keypunch++ is an enhanced fork of Keypunch featuring customizable shortcuts, timed typing tests (15–30 minutes), and selectable themes (System, Light, Dark). Configure these options under **Preferences** in the main menu; choices save automatically.
</div>

<br>

<div align="center">
  <img width="600" alt="Screenshot 2026-12-09 2 36 01 AM" src="https://github.com/user-attachments/assets/ba13b730-c752-47ea-989d-396a7f666b61" />
  <br><br>
  <img width="600" alt="Screenshot 2026-12-09 2 27 57 AM" src="https://github.com/user-attachments/assets/7e34f988-b12a-41ef-9a52-ca8c1b095aab" />
  <br><br>
  <img width="600" alt="Screenshot 2026-12-09 2 27 50 AM" src="https://github.com/user-attachments/assets/b989fc27-a78d-44c7-b2ca-f1d6c7be9593" />
</div>

<br>

Keypunch helps you build fast, accurate typing skills through instant feedback and multilingual support, with options to practice numbers, punctuation, or custom text.

## Installation

### Option 1: Pre-Compiled Release (Fastest — Linux x86_64)

Skip source compilation by downloading the pre-compiled archive from the [Releases](../../releases) page:

1. Download `Keypunch++-linux-x86_64.tar.gz`.
2. Extract and run the installer:
   ```bash
   tar -xzvf Keypunch++-linux-x86_64.tar.gz
   chmod +x install.sh
   ./install.sh
   ```
3. Launch the app:
   ```bash
   keypunch
   ```

*(Requires GTK4 and libadwaita runtime libraries: `libgtk-4-1` and `libadwaita-1-0` on Debian/Ubuntu, or `gtk4` and `libadwaita` on Arch/Fedora.)*

---

### Option 2: Build Locally from Source

#### 1. Install Build Dependencies

* **Debian / Ubuntu / ChromeOS (Crostini):**
  ```bash
  sudo apt update && sudo apt install -y \
    git cargo rustc meson ninja-build \
    libgtk-4-dev libadwaita-1-dev blueprint-compiler gettext
  ```

* **Arch Linux / CachyOS:**
  ```bash
  sudo pacman -S --needed \
    git rust meson ninja gtk4 libadwaita blueprint-compiler gettext
  ```

* **Fedora:**
  ```bash
  sudo dnf install -y \
    git cargo rust meson ninja-build \
    gtk4-devel libadwaita-devel blueprint-compiler gettext
  ```

#### 2. Clone, Compile, and Install

```bash
git clone https://github.com/<your-username>/Keypunch-Plus-Plus.git
cd Keypunch-Plus-Plus
meson setup build --buildtype=release
meson compile -C build
sudo meson install -C build
```
*(Initial compilation takes 10–30 minutes as dependencies build from scratch; subsequent builds are near-instant.)*

#### 3. Run

```bash
keypunch
```

## Credits & Disclaimer

Keypunch++ is an unofficial fork of [Keypunch](https://github.com) by Brage Fuglseth, licensed under the GNU General Public License v3.0 (`GPL-3.0-or-later`). This project is not affiliated with, endorsed, or condoned by the GNOME team or Brage Fuglseth. Bug fixes by Kimi K3.1 Pro.

<br>

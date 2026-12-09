<div align="center">
  <img width="220" alt="Keypunch++ Logo" src="https://github.com" />

  # Keypunch++

  Keypunch++ is an enhanced fork of Keypunch featuring customizable shortcuts, timed typing tests (15–30 minutes), and selectable themes (System, Light, Dark). Configure these options under **Preferences** in the main menu; choices save automatically.
</div>

<br>

<div align="center">
  <img width="600" alt="Keypunch++ Screenshot 1" src="https://github.com" />
  <br><br>
  <img width="600" alt="Keypunch++ Screenshot 2" src="https://github.com" />
  <br><br>
  <img width="600" alt="Keypunch++ Screenshot 3" src="https://github.com" />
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
git clone https://github.com<your-username>/Keypunch-Plus-Plus.git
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

Keypunch++ is a unofficial fork of [Keypunch](https://github.com/bragefuglseth/keypunch) by Brage Fuglseth, licensed under the GNU General Public License v3.0 (`GPL-3.0-or-later`). This project is not condoned by the GNOME team or Brage Fuglseth. Bug fixes made by Kimi K3.1 Pro.


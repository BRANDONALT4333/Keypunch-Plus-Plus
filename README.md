<img width="1400" height="1400" alt="Untitled Design (4) (1)" src="https://github.com/user-attachments/assets/6b58d880-51b8-4d83-8130-28408e90360c" />

# Keypunch++

Keypunch++ is an enhanced version of Keypunch with editable keyboard shortcuts,
15-, 20-, 25-, and 30-minute typing tests, and selectable System, Light (white),
and Dark themes. Open **Preferences** from the main menu to configure them.
Shortcut and theme choices are saved automatically.


<img width="900" height="450" alt="Screenshot 2026-12-09 2 27 27 AM" src="https://github.com/user-attachments/assets/7f32da37-4830-4963-95a5-1e2f3332a347" />
<img width="900" height="450" alt="Screenshot 2026-12-09 2 27 27 AM" src="https://github.com/user-attachments/assets/560518d0-c304-46fc-8d08-0edfa5ef86a7" />
<img width="900" height="450" alt="Screenshot 2026-12-09 2 27 50 AM" src="https://github.com/user-attachments/assets/f73feec0-d200-45f0-a8a6-83bc563647ae" />


There is no doubt that typing on a keyboard is an essential skill in the digital age. Typing fast and accurately gives you more opportunities, more time for what matters to you, and a sense of self-accomplishment.

Keypunch lets you practice typing. Thanks to fast-paced sessions with instant feedback afterwards and a plethora of available languages, you might even have a little fun doing so. With determination, proper technique and some time, you will experience a noticeable increase in both the speed and the accuracy of which your thoughts and ideas are put into words on the screen.

If you are already a racer at typing, Keypunch still has something for you. Try practicing with numbers and punctuation, or choose your own text to type out as fast as you can.

Get ready to accelerate your typing!

## Installation

## Installation

### Option 1: Pre-Compiled Release (Fastest — Linux x86_64)

Skip the ~30-minute Rust/libadwaita compilation by downloading the pre-compiled release archive from the [Releases](../../releases) page:

1. Download `Keypunch++-linux-x86_64.tar.gz` from the latest release.
2. Extract and run the included installer script:
   ```bash
   tar -xzvf Keypunch++-linux-x86_64.tar.gz
   chmod +x install.sh
   ./install.sh
   ```
3. Launch the app from your terminal or app menu:
   ```bash
   keypunch
   ```

*(Note: Ensure you have the standard GTK4 and libadwaita runtime libraries installed on your system: `libgtk-4-1` and `libadwaita-1-0` on Debian/Ubuntu, or `gtk4` and `libadwaita` on Arch/Fedora.)*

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

Use `--buildtype=release` so Meson compiles the optimized release build with the standard application icon and header bar:

```bash
git clone https://github.com/<your-username>/Keypunch-Plus-Plus.git
cd Keypunch-Plus-Plus
meson setup build --buildtype=release
meson compile -C build
sudo meson install -C build
```

*(Note: The initial compile builds `gtk4-rs` and `libadwaita-rs` from scratch and can take 10–30 minutes depending on your CPU/RAM. Subsequent rebuilds take only a few seconds.)*

#### 3. Run

```bash
keypunch
```

## Credits

Keypunch++ is a unofficial fork of [Keypunch](https://github.com/bragefuglseth/keypunch) by Brage Fuglseth, licensed under the GNU General Public License v3.0 (`GPL-3.0-or-later`). This project is not condoned by the GNOME team or Brage Fuglseth. Bug fixes made by Kimi K3.1 Pro.


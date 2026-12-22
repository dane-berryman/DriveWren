# DriveWren

DriveWren is part of [BlueWren OS](https://github.com/dane-berryman/BlueWren-OS), a Cinnamon desktop project for Fedora.

**Refresh. Verify. Preserve.** · WrenLuma · 0.1.0 development build · GPL-3.0-only

DriveWren is a Rust and GTK4 application for checking cold-storage drives and keeping printable A4 maintenance records offline. This release is read-only. Refresh and destructive tests are disabled.

The “Wren” in DriveWren refers to the Australian Superb Fairywren (*Malurus cyaneus*).

Drive Refresh checks readability without rewriting data. Internal SSD refresh depends on firmware and cannot be guaranteed. Fake Drive Detector is a disabled preview for SD, microSD, USB and SSD capacity testing. A read-only scan cannot establish genuine capacity.

## Try it

Run `drivewren` as a regular desktop user. Choose **Drive Refresh**, then select **Practice drive** and press **Start read-only scan** for a simulated 64 MiB read. Select **Preview / Print PDF** to open the saved report in your desktop viewer and press Ctrl+P to print. **Reports & logs** opens the local data folder. **Export history** writes history.json there, replacing the previous export.

For hardware use, install a native package with its root-owned reader and a working desktop Polkit agent. Check the serial number, connection and capacity before starting. Verification reads the whole disk, including unused space. It can slow the system and stress failing media. Prioritise recovery if a drive already shows signs of failure. A successful read cannot validate file contents against a known good backup.

Choose **Advanced Maintenance** and **Run SMART check** for one SMART snapshot. Unknown SMART data may indicate missing smartmontools, an incompatible USB bridge or a failed query. A snapshot is repeated in both report fields for health-only runs. Endurance estimates are based on NVMe percentage used, not a prediction of failure.

Use **Drive notes & schedule** to save a name and storage location together and adjust the per-drive interval. Only a passed full verification advances the date. The default is six calendar months. The main view uses the latest recorded snapshot until another operation runs. Rescan after connecting or disconnecting hardware.

## Build

Use recent stable Rust, Cargo, pkg-config, GTK4 development files and a C linker. On Mint or Ubuntu install build-essential pkg-config libgtk-4-dev. On Fedora install gcc pkgconf-pkg-config gtk4-devel. Install Rust through your distribution or rustup.

~~~sh
cargo test --locked
cargo build --release --locked
target/release/drivewren
~~~

For hardware checks install util-linux, smartmontools, coreutils, pkexec (polkit on Fedora or Arch), xdg-utils and a PDF viewer. A kernel exposing diskseq and BLKGETDISKSEQ is required. Use the native packages below or install the built reader separately from reviewed source with administrator privileges.

~~~sh
sudo install -D -o root -g root -m755 target/release/drivewren-reader /usr/lib/drivewren/drivewren-reader
~~~

## Packages

* On x86_64 Debian-family build hosts install dpkg-dev, squashfs-tools and curl. Run `cargo install cargo-generate-rpm --version 0.21.1 --locked` then `bash packaging/build.sh`. The output directory is dist. Native DEB and RPM packages include both executables. The unsigned local builds require glibc 2.39 or newer. Rebuild from source for older hosts. The AppImage runtime download is checksum pinned. If upstream continuous changes, review and update the digest before rebuilding.
* The thin AppImage uses host GTK4 and a separate host reader. It can run the simulation alone. See [AppImage architecture](https://docs.appimage.org/reference/architecture.html).
* Arch users can put the local drivewren-0.1.0.tar.gz source archive beside PKGBUILD, verify the checksum, then run makepkg -si. The recipe assumes a trusted local archive. ARM64 is experimental.
* Flatpak is a simulation and history build. From a clean source tree run `mkdir -p .cargo && cargo vendor --locked vendor > .cargo/config.toml` then run flatpak-builder with the included manifest and a build directory outside the tree. Install the corresponding GNOME 50 SDK, platform and Rust extension first. No host device or host command permissions are requested. See [sandbox permissions](https://docs.flatpak.org/en/latest/sandbox-permissions.html).
* GitHub Actions tests pushes and pull requests. Version tags also build downloadable workflow artifacts. The native release workflow publishes v0.1.0 as an unsigned prerelease when its release notes land on main.

## Validation and limits

Built locally on Linux Mint 27 x86_64. Eight automated tests and the separate GTK navigation test passed. The GTK simulation and AppImage extraction run produced A4 PDFs. The reader was tested for rejection of unprivileged requests only. Real SMART, Polkit authorization, raw scans, removal during I/O, printer output, mounted loop devices, package installation, Fedora, Arch, Flatpak, ARM64 and other desktops remain unverified. See [safety](docs/SAFETY.md) and [architecture](docs/ARCHITECTURE.md).

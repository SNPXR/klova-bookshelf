# Upload KLOVA Bookshelf to GitHub and build the Kindle package

This is the merged project source. The original bookshelf artwork and the pre-build audit fixes are already included. You do not need to merge the two original ZIP files again.

## Upload the source

Use the Windows walkthrough in [`BUILD-ON-WINDOWS.md`](BUILD-ON-WINDOWS.md). The existing repository is:

`https://github.com/snpxr/klova-bookshelf`

The GitHub repository must contain the project files at its root, including `.github/`, `app/`, `kpm-package/`, `preview/`, and `scripts/`.

## Build

On GitHub, open **Actions** → **Build standalone Kindle package** → **Run workflow** on `main`. Download the `klova-bookshelf-kpkg` artifact from the completed run. The artifact should contain a `.kpkg` package.

## Install only after verification

A `.kpkg` is the KPM-installable package format. The source ZIP is not installable directly. KPM packages are created with the official `kpm-helper.py` tool; their `install.sh`, `launch.sh`, and `uninstall.sh` hooks are run by KPM. See the official [KPM package guide](https://kindlemodding.org/kindle-dev/kpm/creating-a-package.html).

Do not install an unverified build as a stable release. The Slint Kindle backend is experimental and its published tested-device list does not include Kindle Basic 11th Gen 2024 (KT6). A successful cross-compile alone does not prove that the app will launch or receive touch input correctly on that device.

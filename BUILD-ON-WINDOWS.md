# Build KLOVA Bookshelf on Windows

This project is a standalone native Kindle app. It does not run inside KOReader. The merged source includes the original bookshelf artwork plus the pre-build audit fixes.

## 1. Put the project in your existing GitHub repository

1. Download and extract this project ZIP.
2. Open your existing local `klova-bookshelf` repository folder in GitHub Desktop (the repository is `snpxr/klova-bookshelf`).
3. Copy the **contents** of the extracted `klova-bookshelf` folder into that repository folder. Merge folders and replace matching files when Windows asks.
4. In GitHub Desktop, review the changed files. Commit them with the summary `Prepare KLOVA Bookshelf standalone build`, then click **Push origin**.

Do not upload the source ZIP as a KPM package. It is source code, not an installable Kindle package.

## 2. Run the GitHub build

1. Open `https://github.com/snpxr/klova-bookshelf` in a browser.
2. Open the **Actions** tab.
3. Select **Build standalone Kindle package**.
4. Choose **Run workflow** on the `main` branch.
5. Open the completed run and download the `klova-bookshelf-kpkg` artifact.

The build should contain a `.kpkg` file. If the workflow fails, open the failed step and share its error log; do not try random Kindle search-bar commands.

## 3. Test before installing

The current code is an early native bookshelf and wireless-transfer prototype. It scans EPUB, PDF and TXT files and provides a Wi-Fi upload page. It is not yet a full EPUB/PDF reader, and the Kindle framebuffer backend has not been confirmed on the Kindle Basic 11th Gen (2024 / KT6).

Do not install an unverified package as though it were a stable release. First share the GitHub Actions result so the package can be checked. Once there is a successful build, we will check package contents and then install it through KPM.

## Kindle data folder

The app stores imported books under:

`/mnt/us/books/KlovaBookshelf/Library`

The wireless transfer server uses port `8787` and a one-session six-digit code shown in the app. Use it only on a trusted Wi-Fi network shared with your laptop.

# Upload this project to GitHub and build with KPM

1. Download and extract the project ZIP.
2. Create an empty public GitHub repository named `klova-bookshelf` (do not initialise it with a README).
3. Open PowerShell in the extracted project root and run:

```powershell
git init
git add .
git commit -m "Initial standalone Bookshelf port"
git branch -M main
git remote add origin https://github.com/YOUR-USERNAME/klova-bookshelf.git
git push -u origin main
```

4. On GitHub, open **Actions** and run **Build standalone Kindle package**. The workflow cross-compiles for ARMv7 musl, creates a KPM package using the official `kpm-helper.py`, and uploads a `.kpkg` artifact.
5. Download the artifact and test it on a KT6 device. The backend is experimental on this model; a successful build is not proof that it launches or handles touch correctly.
6. Only after successful device testing, create a KPM repository with the official helper, add the `.kpkg`, publish the repository on GitHub Pages, and add that repository URL in KPM.

KPM package install command (only after a tested package is present in your feed):

```sh
;kpm add-repo https://YOUR-USERNAME.github.io/YOUR-KPM-FEED/manifest.json
;kpm update
;kpm install klova-bookshelf
```

Do not upload the source ZIP itself as a KPM package. KPM installs `.kpkg` archives created from a package folder by `kpm-helper.py`.

---
description: Standards for truthful release metadata, technical SEO/JSON-LD parity, cross-platform package manifest consistency, and mandatory local lint validation.
---
# Discoverability & Packaging Standards

Always apply these rules when updating release metadata, documentation/SEO assets, or package manifests in KaaL File Explorer.

## 1. Truthful Metadata, Hashes & Benchmarks
- Never fabricate version numbers, download URLs, SHA-256 checksums, release dates, or performance metrics.
- Extract authoritative values strictly from primary sources:
  - **Version, license, package metadata**: `Cargo.toml`
  - **Live release tags & asset URLs**: `gh release view`
  - **Checksums**: Official `SHA256SUMS.txt` or exact streamed archive bytes (`curl -sLf <url> | sha256sum`, never appending `-w` output into stdout)
  - **Benchmarks**: Verified runs of `scripts/benchmark.sh`
- Keep `installer.sh` `VERSION` synchronized with `Cargo.toml`.

## 2. Technical SEO & JSON-LD Parity (`docs/`)
- Keep structured data accurate and aligned with the latest release tag and live URLs:
  - `SoftwareApplication` JSON-LD (`softwareVersion`, `operatingSystem`, `applicationCategory`, `license`, `downloadUrl`)
  - `VideoObject` JSON-LD (for demo/walkthrough videos when present)
- Keep `sitemap.xml` and `robots.txt` valid and synchronized with published pages under `docs/`.

## 3. Cross-Platform Manifest Parity (`packaging/`)
- Maintain version, URL, license, description, and checksum parity across all package managers:
  - `packaging/aur/` (`kaaal-file-explorer`, `kaaal-file-explorer-bin`, `kaaal-file-explorer-git` — both `PKGBUILD` and `.SRCINFO`)
  - `packaging/flathub/` (`.yml` tag and `.metainfo.xml` releases, URLs, and screenshots)
  - `packaging/winget/` (`Kaal581993.KaaLFileExplorer*.yaml` with matching `PackageVersion`, `InstallerUrl`, and uppercase `InstallerSha256`)
  - `packaging/homebrew/` (`kaaal-file-explorer.rb`)
  - `packaging/scoop/` (`kaaal-file-explorer.json`)
- Maintain zero stale duplicate version directories (e.g., remove superseded nested version folders under `packaging/winget/manifests/`).
- Avoid `sha256sums=('SKIP')` / `sha256sums = SKIP` for tagged tarball sources (`kaaal-file-explorer`); always pin the exact verified SHA-256 hash.

## 4. Mandatory Local Lint Validation
Before claiming completion of any packaging or metadata update, run and report the results of:
- `xmllint --noout` on XML files (`*.metainfo.xml`, `sitemap.xml`)
- `appstreamcli validate --pedantic` on `packaging/flathub/io.github.kaal581993.KaalFileExplorer.metainfo.xml`
- `desktop-file-validate` on `data/kaaal-file-explorer.desktop.in`
- YAML and JSON syntax validation (e.g., Python `yaml.safe_load` / `json.load`) across `packaging/`

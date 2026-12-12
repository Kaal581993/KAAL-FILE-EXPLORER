cask "kaaal-file-explorer" do
  version "2.0.0"
  sha256 "39d3e15d0ccfd8e5e97576fcf5d96772ae237c133993d9c97b484b72a0ba32c6"

  url "https://github.com/Kaal581993/KAAL-FILE-EXPLORER/releases/download/v#{version}/kaaal-file-explorer-#{version}-macos-arm64.dmg"
  name "KaaL File Explorer"
  desc "Cross-platform Rust + Qt 6/QML File Explorer, Drives/NTFS Manager, KDE Themes, LAN Airdrop & All-in-One Studio"
  homepage "https://github.com/Kaal581993/KAAL-FILE-EXPLORER"

  app "KaaL File Explorer.app"

  zap trash: [
    "~/.config/kaal/file-explorer",
    "~/Library/Application Support/kaaal-file-explorer",
  ]
end

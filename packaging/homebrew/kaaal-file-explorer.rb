cask "kaaal-file-explorer" do
  version "2.2.0"
  sha256 "686ef0c1887e4b650b1918cb49c21b7d60484602eaec6b6840662c05a5fec271"

  url "https://github.com/Kaal581993/KAAL-FILE-EXPLORER/releases/download/v#{version}/kaaal-file-explorer-#{version}-macos-arm64.dmg"
  name "KaaL File Explorer"
  desc "Cross-platform Rust + Qt 6/QML File Explorer with Greedy Low-TBW I/O, Drives/NTFS Manager, Auto GitHub Ops, KDE Themes, LAN Airdrop & All-in-One Studio"
  homepage "https://github.com/Kaal581993/KAAL-FILE-EXPLORER"

  app "KaaL File Explorer.app"

  zap trash: [
    "~/.config/kaal/file-explorer",
    "~/Library/Application Support/kaaal-file-explorer",
  ]
end

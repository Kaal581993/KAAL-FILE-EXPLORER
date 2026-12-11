cask "kaaal-file-explorer" do
  version "0.1.0"
  sha256 "57f64403c9936f88ba06418d47e5a0c4533667970fbdd74680a353329ad6c91b"

  url "https://github.com/Kaal581993/KAAL-FILE-EXPLORER/releases/download/v#{version}/kaaal-file-explorer-#{version}-macos-arm64.dmg"
  name "KaaL File Explorer"
  desc "Cross-platform Rust + Qt 6/QML File Explorer, Cleaners, LAN Airdrop & All-in-One Studio"
  homepage "https://github.com/Kaal581993/KAAL-FILE-EXPLORER"

  app "KaaL File Explorer.app"

  zap trash: [
    "~/.config/kaal/file-explorer",
    "~/Library/Application Support/kaaal-file-explorer",
  ]
end

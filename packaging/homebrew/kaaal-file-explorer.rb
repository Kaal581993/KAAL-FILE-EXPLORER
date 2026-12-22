cask "kaaal-file-explorer" do
  version "2.5.0"
  sha256 "83b6089c49fe01050cad27a45ca1380eb1336005ddd25dd8ebe52f7a9d4f8388"

  url "https://github.com/Kaal581993/KAAL-FILE-EXPLORER/releases/download/v#{version}/kaaal-file-explorer-#{version}-macos-arm64.dmg"
  name "KaaL File Explorer"
  desc "Cross-platform Rust + Qt 6/QML File Explorer with Low-TBW I/O, Noise Cancel Studio, OBS Capture & Auto-Updater"
  homepage "https://github.com/Kaal581993/KAAL-FILE-EXPLORER"

  livecheck do
    url :url
    strategy :github_latest
  end

  app "KaaL File Explorer.app"

  zap trash: [
    "~/.config/file-explorer",
    "~/.config/kaal/file-explorer",
    "~/.local/share/kaaal-file-explorer",
    "~/Library/Application Support/kaaal-file-explorer",
  ]
end

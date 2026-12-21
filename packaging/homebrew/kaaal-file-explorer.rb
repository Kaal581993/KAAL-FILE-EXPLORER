cask "kaaal-file-explorer" do
  version "2.4.0"
  sha256 "28639fe200220b4ef01401dab0a0cfd0fc8ea9c27f4dbc44c8cc0a1fb424e18d"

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

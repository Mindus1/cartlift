cask "cartlift" do
  version "@VERSION@"
  sha256 "@SHA256@"

  url "https://github.com/Mindus1/cartlift/releases/download/v#{version}/Cartlift-v#{version}-macos-universal.dmg"
  name "Cartlift"
  desc "Extracts and converts Nintendo Switch game packages"
  homepage "https://github.com/Mindus1/cartlift"

  livecheck do
    url :url
    strategy :github_latest
  end

  auto_updates true
  depends_on macos: :sequoia

  app "Cartlift.app"

  zap trash: [
    "~/Library/Application Support/Cartlift",
    "~/Library/Caches/io.github.mindus1.cartlift",
    "~/Library/HTTPStorages/io.github.mindus1.cartlift",
    "~/Library/Preferences/io.github.mindus1.cartlift.plist",
    "~/Library/Saved Application State/io.github.mindus1.cartlift.savedState",
  ]

  caveats <<~EOS
    Apple hasn't checked Cartlift, so macOS refuses to open it the first time.
    To allow it, try to open it once, then go to
      System Settings > Privacy & Security
    and click "Open Anyway" next to Cartlift.
  EOS
end

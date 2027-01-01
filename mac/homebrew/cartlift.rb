cask "cartlift" do
  version "@VERSION@"
  sha256 "@SHA256@"

  url "https://github.com/ferrichrome/cartlift/releases/download/v#{version}/Cartlift-v#{version}-macos-universal.dmg"
  name "Cartlift"
  desc "Extracts and converts Nintendo Switch game packages"
  homepage "https://github.com/ferrichrome/cartlift"

  livecheck do
    url :url
    strategy :github_latest
  end

  auto_updates true
  depends_on macos: :sequoia

  app "Cartlift.app"

  # Up to 0.2.1 the ID was another one.
  zap trash: [
    "~/Library/Application Support/Cartlift",
    "~/Library/Caches/io.github.ferrichrome.cartlift",
    "~/Library/Caches/io.github.mindus1.cartlift",
    "~/Library/HTTPStorages/io.github.ferrichrome.cartlift",
    "~/Library/HTTPStorages/io.github.mindus1.cartlift",
    "~/Library/Preferences/io.github.ferrichrome.cartlift.plist",
    "~/Library/Preferences/io.github.mindus1.cartlift.plist",
    "~/Library/Saved Application State/io.github.ferrichrome.cartlift.savedState",
    "~/Library/Saved Application State/io.github.mindus1.cartlift.savedState",
  ]

  caveats <<~EOS
    Cartlift isn't registered with Apple, so macOS refuses to open it until you
    allow it. Try to open it once, then go to
      System Settings > Privacy & Security
    and click "Open Anyway" next to Cartlift.
  EOS
end

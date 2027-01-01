# Cartlift for Homebrew

[Cartlift](https://github.com/ferrichrome/cartlift) takes Nintendo Switch game packages apart, converts them, and makes copies for older firmware. This is its Homebrew tap for macOS 15 and newer.

```
brew install --cask ferrichrome/cartlift/cartlift
```

Cartlift isn't registered with Apple, so macOS refuses to open it until you allow it. Try to open it once, then go to **System Settings > Privacy & Security** and click **Open Anyway**. Later versions come through Cartlift's own updates.

To remove it with its settings:

```
brew uninstall --cask --zap cartlift
```

A workflow writes the cask after each release from [mac/homebrew/cartlift.rb](https://github.com/ferrichrome/cartlift/blob/main/mac/homebrew/cartlift.rb). Please report problems [there](https://github.com/ferrichrome/cartlift/issues), too.

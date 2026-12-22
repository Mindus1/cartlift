# Cartlift for Homebrew

[Cartlift](https://github.com/Mindus1/cartlift) takes Nintendo Switch game packages apart, converts them, and makes copies for older firmware. This is its Homebrew tap for macOS 15 and newer.

```
brew install --cask mindus1/cartlift/cartlift
```

Apple hasn't checked Cartlift, so macOS refuses to open it the first time. Try to open it once, then go to **System Settings > Privacy & Security** and click **Open Anyway**. After that, Cartlift keeps itself up to date.

To remove it with its settings:

```
brew uninstall --cask --zap cartlift
```

The cask is written by a workflow after each release. Its source is [mac/homebrew/cartlift.rb](https://github.com/Mindus1/cartlift/blob/main/mac/homebrew/cartlift.rb), and that is also the place for changes and problems.

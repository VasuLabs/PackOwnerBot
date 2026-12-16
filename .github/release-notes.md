## Download and run

No Rust toolchain needed. Pick the archive for your system, extract it and start the binary.

| Platform | Archive |
| --- | --- |
| Linux x86_64 | `packownerbot-x86_64-unknown-linux-musl.tar.gz` |
| Linux arm64 | `packownerbot-aarch64-unknown-linux-musl.tar.gz` |
| Linux armv7 | `packownerbot-armv7-unknown-linux-musleabihf.tar.gz` |
| Android arm64 (Termux) | `packownerbot-aarch64-linux-android.tar.gz` |
| Android armv7 (Termux) | `packownerbot-armv7-linux-androideabi.tar.gz` |
| macOS Intel | `packownerbot-x86_64-apple-darwin.tar.gz` |
| macOS Apple silicon | `packownerbot-aarch64-apple-darwin.tar.gz` |
| Windows x86_64 | `packownerbot-x86_64-pc-windows-msvc.zip` |
| Windows arm64 | `packownerbot-aarch64-pc-windows-msvc.zip` |

Get `API_ID` and `API_HASH` from [my.telegram.org](https://my.telegram.org) and a bot token from [@BotFather](https://t.me/BotFather).

### Linux, macOS and Termux

```bash
curl -LO https://github.com/VasuLabs/PackOwnerBot/releases/download/@TAG@/packownerbot-x86_64-unknown-linux-musl.tar.gz
tar -xzf packownerbot-*.tar.gz
cd packownerbot-*/

export API_ID=12345 API_HASH=your_hash BOT_TOKEN=123:token
./packownerbot
```

Replace the archive name in the `curl` line with the one for your platform. If the file will not start, run `chmod +x packownerbot`. On macOS, run `xattr -d com.apple.quarantine packownerbot` if the download is blocked.

### Windows (PowerShell)

```powershell
Invoke-WebRequest https://github.com/VasuLabs/PackOwnerBot/releases/download/@TAG@/packownerbot-x86_64-pc-windows-msvc.zip -OutFile packownerbot.zip
Expand-Archive packownerbot.zip .
cd packownerbot-*

$env:API_ID = "12345"
$env:API_HASH = "your_hash"
$env:BOT_TOKEN = "123:token"
.\packownerbot.exe
```

Once it is running, open your bot in Telegram and send it a sticker. The session file `packownerbot.session` holds the login, so keep it private.

### Verify the download

Download `SHA256SUMS` from the assets below and run `sha256sum -c --ignore-missing SHA256SUMS` next to the archive.

If the public [@PackOwnerBot](https://t.me/PackOwnerBot) does not respond, the host has turned it off on their side. Run your own copy with the steps above.

## Changes

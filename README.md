# PackOwnerBot

A small Telegram bot that reads a sticker and shows who created its pack. It is written in Rust on [ferogram](https://github.com/ankit-chaubey/ferogram) 0.6.9 and talks to Telegram over MTProto.

Live instance: [@PackOwnerBot](https://t.me/PackOwnerBot)

If the live instance does not reply, the host has switched it off on their side. That is expected and nothing is wrong with the project. You can run your own copy in a couple of minutes, as described below.

## What it shows

Each sticker set has a 64-bit ID that the Bot API does not expose. The bot splits it as follows:

| Field | Bits |
| --- | --- |
| Creator ID | upper 32 |
| Increment set ID | lower 24 |

If bits 24 to 31 are not zero, the increment ID is reported as `Unavailable`.

## Run your own bot

You need three things: a bot token, an API ID and an API hash. Then download a ready-made binary and start it. No Rust toolchain is required.

### 1. Get your credentials

- Create a bot with [@BotFather](https://t.me/BotFather) and copy the bot token.
- Log in at [my.telegram.org](https://my.telegram.org), open API development tools and copy `API_ID` and `API_HASH`.

### 2. Download the binary

Open the [latest release](https://github.com/VasuLabs/PackOwnerBot/releases/latest) and download the archive that matches your system.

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

Each release also has a `SHA256SUMS` file if you want to verify the download.

### 3. Extract and run

Linux, macOS and Termux:

```bash
tar -xzf packownerbot-*.tar.gz
cd packownerbot-*/

export API_ID=12345 API_HASH=your_hash BOT_TOKEN=123:token
./packownerbot
```

If the system refuses to start the file, mark it executable with `chmod +x packownerbot`. On macOS, a downloaded binary may be quarantined; clear it with `xattr -d com.apple.quarantine packownerbot`.

Windows (PowerShell):

```powershell
Expand-Archive packownerbot-*.zip .
cd packownerbot-*

$env:API_ID = "12345"
$env:API_HASH = "your_hash"
$env:BOT_TOKEN = "123:token"
.\packownerbot.exe
```

When the bot is running, open your bot in Telegram and send it any sticker.

### Using a .env file

The bot reads plain environment variables and does not load `.env` by itself. The archive includes `.env.example`; copy it to `.env`, fill it in and load it before starting:

```bash
cp .env.example .env
set -a; . ./.env; set +a
./packownerbot
```

### Keeping it running

On a server, run it under `systemd`, `tmux` or `screen` so it survives a closed terminal. In Termux, `tmux` plus `termux-wake-lock` keeps it alive in the background.

## Configuration

| Variable | Required | Default |
| --- | --- | --- |
| `API_ID` | yes | |
| `API_HASH` | yes | |
| `BOT_TOKEN` | yes | |
| `SESSION_PATH` | no | `packownerbot.session` |
| `RUST_LOG` | no | `packownerbot=info,ferogram=warn` |

The session file holds the login, so keep it private. Delete it if you switch to a different bot token.

## Build from source

Only needed if you want to change the code. Requires Rust 1.88 or newer.

```bash
git clone https://github.com/VasuLabs/PackOwnerBot
cd PackOwnerBot
cargo build --release
```

The binary is written to `target/release/packownerbot`. Set your credentials and run it:

```bash
export API_ID=12345 API_HASH=your_hash BOT_TOKEN=123:token
./target/release/packownerbot
```

Or build and run in one step:

```bash
API_ID=12345 API_HASH=your_hash BOT_TOKEN=123:token cargo run --release
```

On Windows (PowerShell), set `$env:API_ID`, `$env:API_HASH` and `$env:BOT_TOKEN` first, then run `.\target\release\packownerbot.exe`.

## Python alternatives

Telethon and Pyrogram versions of the same bot live in [`alternative/`](alternative). They are handy if you would rather run Python than a binary.

## Support

Stuck setting it up or have a question? Message [@ankify](https://t.me/ankify) on Telegram. You can also open an issue on [GitHub](https://github.com/VasuLabs/PackOwnerBot/issues).

## License

MIT

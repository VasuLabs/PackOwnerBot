# PackOwnerBot

A small Telegram bot that reads a sticker and shows who created its pack. It is written in Rust on [ferogram](https://github.com/ankit-chaubey/ferogram) 0.6.9 and talks to Telegram over MTProto.

Live instance: [@PackOwnerBot](https://t.me/PackOwnerBot)

## What it shows

Each sticker set has a 64-bit ID that the Bot API does not expose. The bot splits it as follows:

| Field | Bits |
| --- | --- |
| Creator ID | upper 32 |
| Increment set ID | lower 24 |

If bits 24 to 31 are not zero, the increment ID is reported as `Unavailable`.

## Install

Download the archive for your platform from the Releases page, or build from source with Rust 1.88 or newer:

```bash
cargo build --release
```

| Platform | Archive suffix |
| --- | --- |
| Linux x86_64 | `x86_64-unknown-linux-musl` |
| Linux arm64 | `aarch64-unknown-linux-musl` |
| Linux armv7 | `armv7-unknown-linux-musleabihf` |
| Android arm64 (Termux) | `aarch64-linux-android` |
| macOS Intel | `x86_64-apple-darwin` |
| macOS Apple silicon | `aarch64-apple-darwin` |
| Windows x86_64 | `x86_64-pc-windows-msvc` |
| Windows arm64 | `aarch64-pc-windows-msvc` |

## Configure

Get `API_ID` and `API_HASH` from [my.telegram.org](https://my.telegram.org) and a bot token from [@BotFather](https://t.me/BotFather).

| Variable | Required | Default |
| --- | --- | --- |
| `API_ID` | yes | |
| `API_HASH` | yes | |
| `BOT_TOKEN` | yes | |
| `SESSION_PATH` | no | `packownerbot.session` |
| `RUST_LOG` | no | `packownerbot=info,ferogram=warn` |

## Run

```bash
export API_ID=12345 API_HASH=your_hash BOT_TOKEN=123:token
./packownerbot
```

The session file holds the login, so keep it private. Delete it if you switch to a different bot token.

## Release

Push a tag such as `v1.0.0`. GitHub Actions builds every platform and attaches the archives and `SHA256SUMS` to a release.

## License

MIT

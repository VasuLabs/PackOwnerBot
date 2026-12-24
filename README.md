<div align="center">

<img src="assets/packownerbot.png" width="140" alt="PackOwnerBot">

# PackOwnerBot

**Send a sticker. Find who made the pack.**

[![Release](https://img.shields.io/github/v/release/VasuLabs/PackOwnerBot?color=7c5cff&logo=github&style=flat-square&labelColor=1f2430)](https://github.com/VasuLabs/PackOwnerBot/releases/latest)
[![Rust](https://img.shields.io/badge/rust-1.88%2B-f74c00?logo=rust&style=flat-square&labelColor=1f2430)](https://www.rust-lang.org)
[![License](https://img.shields.io/badge/license-MIT-2ea44f?style=flat-square&labelColor=1f2430)](LICENSE)


[Try the bot](https://t.me/PackOwnerBot) · [Download](https://github.com/VasuLabs/PackOwnerBot/releases/latest) · [Channel](https://t.me/VasuLabs)

</div>

## What it does

Send the bot any sticker and it replies like this:

```
🧩 Sticker Pack Info

👤 Creator ID: 93602376
🆔 Increment set ID: 2
👦 Name: AnKiT
🌐 Username: @ankify
```

Sometimes Telegram won't share the username. When that happens, the bot gives you buttons to ask Rose or Yukkie.

> [!NOTE]
> The [live bot](https://t.me/PackOwnerBot) may sometimes be offline. That is expected. You can run your own below.

## Run your own

First, grab three things:

| You need | Get it from |
| --- | --- |
| `BOT_TOKEN` | [@BotFather](https://t.me/BotFather) |
| `API_ID` and `API_HASH` | [my.telegram.org](https://my.telegram.org) |

Then pick one of the two ways below.

### 🚀 Option 1: Download a release (recommended)

No Rust needed. Download the file for your device from the [latest release](https://github.com/VasuLabs/PackOwnerBot/releases/latest).

| Your device | Pick the file with |
| --- | --- |
| Android (Termux), most phones | `aarch64-linux-android` |
| Android (Termux), older phones | `armv7-linux-androideabi` |
| Linux PC or VPS | `x86_64-unknown-linux-musl` |
| Linux ARM64 | `aarch64-unknown-linux-musl` |
| Raspberry Pi, 32-bit | `armv7-unknown-linux-musleabihf` |
| Mac, Apple silicon | `aarch64-apple-darwin` |
| Mac, Intel | `x86_64-apple-darwin` |
| Windows | `x86_64-pc-windows-msvc` |
| Windows on ARM | `aarch64-pc-windows-msvc` |

Extract it and add your details:

```bash
tar -xzf packownerbot-*.tar.gz
cd packownerbot-*/
cp .env.example .env
nano .env
```

Start the bot:

```bash
set -a; . ./.env; set +a
./packownerbot
```

If the file won't start, run `chmod +x packownerbot`. On macOS, if it is blocked, run `xattr -d com.apple.quarantine packownerbot`.

<details>
<summary>On Windows</summary>

Unzip the file, open PowerShell in that folder and run:

```powershell
$env:API_ID = "12345"
$env:API_HASH = "your_hash"
$env:BOT_TOKEN = "123:token"
.\packownerbot.exe
```

</details>

### 🛠 Option 2: Build from source

Use this if you want to change the code. You need Rust 1.88 or newer.

```bash
git clone https://github.com/VasuLabs/PackOwnerBot
cd PackOwnerBot
cp .env.example .env
nano .env
```

Build and start:

```bash
set -a; . ./.env; set +a
cargo run --release
```

That's it. Open your bot and send a sticker.

## Good to know

- **Keep it running:** use `tmux`, and on Termux also run `termux-wake-lock`.
- **Stay safe:** never share your `.env` or `.session` file.
- **New bot token:** delete `packownerbot.session` first.

<details>
<summary>Extra settings and details</summary>

| Variable | Default |
| --- | --- |
| `SESSION_PATH` | `packownerbot.session` |
| `RUST_LOG` | `packownerbot=info,ferogram=warn` |

Every sticker pack has a 64-bit ID. The upper 32 bits are the creator ID and the lower 24 bits are the increment ID. If bits 24 to 31 are not zero, the increment ID shows as `Unavailable`.
</details>

## Python alternatives

Telethon and Pyrogram versions of the bot are in [`alternative/`](alternative), if you would rather run Python. They cover the basic ID lookup.

## Support

Have a question? Message [@ankify](https://t.me/ankify) on Telegram or open an [issue](https://github.com/VasuLabs/PackOwnerBot/issues).

## License

[MIT](LICENSE)

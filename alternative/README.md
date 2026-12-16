# Python alternatives

Telethon and Pyrogram versions of PackOwnerBot. They do the same job as the Rust bot in the main repository: reply to a sticker with the creator ID and increment set ID of its pack. Use these if you would rather run a small Python script than a binary.

Live instance: [@PackOwnerBot](https://t.me/PackOwnerBot). If it does not reply, the host has switched it off on their side. Run your own copy as described below.

## How the ID is read

The bot looks up the sticker's pack with `messages.getStickerSet` over MTProto. The returned `StickerSet.id` is a 64-bit value that the Bot API does not expose:

```python
creator_id = sid >> 32
increment_id = sid & 0xFFFFFFFF if not (sid >> 24) & 0xFF else None
```

The upper 32 bits are the creator's user ID. The lower 24 bits are the increment set ID. If bits 24 to 31 are set, the increment ID is reported as unavailable.

The bot token only authenticates the bot. Both scripts talk to Telegram over MTProto directly, so you do not need a separate Bot API setup.

## Layout

```
alternative/
  telethon/bot.py
  pyrogram/bot.py
```

Each script is standalone. Pick one.

## Run

You need an `API_ID` and `API_HASH` from [my.telegram.org](https://my.telegram.org) and a bot token from [@BotFather](https://t.me/BotFather). Python 3.9 or newer is required.

Telethon:

```bash
pip install telethon
```

Pyrogram:

```bash
pip install pyrogram tgcrypto
```

Open the script you chose, fill in the three values near the top, then start it:

```python
API_ID = 12345678
API_HASH = "your_api_hash"
BOT_TOKEN = "123456:your_bot_token"
```

```bash
python telethon/bot.py
# or
python pyrogram/bot.py
```

Send your bot a sticker to test it. Example reply:

```
Sticker Pack Info

Creator ID: 93602376
Increment set ID: 2
```

The first run creates a local session file next to the script. It holds the bot's login, so keep it private and do not commit it. Delete it if you change the bot token.

## Notes

- The creator ID can belong to an official Telegram account or a deleted user.
- Stickers that are not part of a pack have no pack ID to read.
- The Pyrogram script uses slightly different reply wording than the Telethon and Rust versions.
- The Rust bot in the main repository ships as prebuilt binaries on the [releases page](https://github.com/VasuLabs/PackOwnerBot/releases/latest) and handles errors and shutdown more carefully, so prefer it for anything long-running.

Need help? Message [@ankify](https://t.me/ankify) on Telegram.

Source: https://github.com/VasuLabs/PackOwnerBot

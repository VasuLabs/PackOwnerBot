from telethon import TelegramClient, events
from telethon.tl.types import DocumentAttributeSticker
from telethon.tl.functions.messages import GetStickerSetRequest

API_ID = 12345678
API_HASH = "YOUR_API_HASH"
BOT_TOKEN = "YOUR_BOT_TOKEN"

client = TelegramClient(
    "bot",
    API_ID,
    API_HASH
).start(bot_token=BOT_TOKEN)


@client.on(events.NewMessage(pattern=r"/start|/help"))
async def start_help_handler(event):
    await event.reply(
        "━━━ ◈ **Find Pack's Owner** ◈ ━━━\n\n"
        "Send any **sticker** and I’ll tell you\n"
        "who created that sticker pack.\n\n"
        "🔗 **Source Code**:\n"
        "https://github.com/ankit-chaubey/PackOwnerBot"
    )


@client.on(events.NewMessage)
async def sticker_handler(event):
    msg = event.message

    if msg.text and msg.text.startswith("/"):
        return

    if not msg.document:
        await event.reply("Send a **sticker** and I’ll tell you who created that sticker pack.")
        return

    sticker_attr = None
    for attr in msg.document.attributes:
        if isinstance(attr, DocumentAttributeSticker):
            sticker_attr = attr
            break

    if not sticker_attr or not sticker_attr.stickerset:
        return

    try:
        result = await client(
            GetStickerSetRequest(
                stickerset=sticker_attr.stickerset,
                hash=0
            )
        )

        if not result or not result.set:
            return

        sid = result.set.id

        creator_id = sid >> 32
        internal_id = (sid & 0xFFFFFFFF) if not ((sid >> 24) & 0xFF) else None

        text = "🧩 **Sticker Pack Info**\n\n"
        text += f"👤 **Creator ID:** `{creator_id}`\n"
        if internal_id is not None:
            text += f"🆔 **Increment set ID:** `{internal_id}`"
        else:
            text += "🆔 **Increment set ID:** `Unavailable`"

        await event.reply(text)

    except Exception:
        pass


print("🤖 Bot is running...")
client.run_until_disconnected()


"""
🧑🏻‍💻 Ankit Chaubey
📩 Email: m.ankitchaubey@gmail.com
🌐 GitHub: https://github.com/ankit-chaubey
📬 Telegram:
   • Support: @ankify
"""

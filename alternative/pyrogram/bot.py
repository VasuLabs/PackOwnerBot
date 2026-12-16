from pyrogram import Client, filters, types
from pyrogram.raw.types.messages.sticker_set import StickerSet
from pyrogram.raw.functions.messages import GetStickerSet
from pyrogram.raw.types import InputStickerSetShortName

API_ID = ""
API_HASH = ""
BOT_TOKEN = ""

app = Client("stickers", api_id=API_ID, api_hash=API_HASH, bot_token=BOT_TOKEN)


async def send_owner_message(message: types.Message, set_id: int) -> None:
    user_id = set_id >> 32
    set_increment_id = set_id & 0xFFFFFFFF if not (set_id >> 24 & 0xFF) else None

    response_text = f"""📝 **Sticker Pack Information**  
👤 **Owner ID:** `{user_id}`  
🆔 **Sticker Set Increment ID:** `{set_increment_id if set_increment_id else 'Not Available'}`"""

    await message.reply(response_text)


@app.on_message(filters.command("start"))
async def start_command(client: Client, message: types.Message) -> None:
    await message.reply("👋 Send me any sticker, and I'll tell you who created the sticker pack!")


@app.on_message(filters.sticker)
async def sticker_handler(client: Client, message: types.Message) -> None:
    sticker_short_name = message.sticker.set_name
    if not sticker_short_name:
        return

    response: StickerSet = await client.invoke(
        GetStickerSet(stickerset=InputStickerSetShortName(short_name=sticker_short_name), hash=0)
    )

    if response:
        await send_owner_message(message, set_id=response.set.id)


if __name__ == "__main__":
    app.run()

use std::sync::Arc;

use anyhow::{Result, bail};
use ferogram::update::IncomingMessage;
use ferogram::{Button, Client, InlineKeyboard, InputMessage, tl};

use crate::pack::PackId;
use crate::request::Request;
use crate::{profile, text};

pub async fn handle(client: Client, message: IncomingMessage, username: Option<Arc<str>>) {
    let reply = match Request::from_message(&message, username.as_deref()) {
        Request::Welcome => InputMessage::html(text::START),
        Request::Hint => InputMessage::html(text::HINT),
        Request::Sticker(set) => match fetch_pack(&client, set).await {
            Ok(pack) => {
                let id = pack.creator_id();
                let profile = profile::fetch(&client, id).await;
                InputMessage::html(text::pack_info(pack, &profile)).reply_markup(buttons(id))
            }
            Err(error) => {
                tracing::warn!(error = %format!("{error:#}"), "sticker pack lookup failed");
                InputMessage::html(text::LOOKUP_FAILED)
            }
        },
        Request::Ignore => return,
    };

    if let Err(error) = message.reply(reply).await {
        tracing::warn!(%error, "failed to send a reply");
    }
}

fn buttons(id: u64) -> tl::enums::ReplyMarkup {
    let button = |label: &str, bot: &str| {
        Button::url(label, format!("https://t.me/{bot}?text=%2Finfo%20{id}"))
    };
    InlineKeyboard::new()
        .row([button("Ask Rose", "MissRose_bot"), button("Ask Yukkie", "YukkieBot")])
        .into_markup()
}

async fn fetch_pack(client: &Client, stickerset: tl::enums::InputStickerSet) -> Result<PackId> {
    let request = tl::functions::messages::GetStickerSet {
        stickerset,
        hash: 0,
    };

    match client.invoke(&request).await? {
        tl::enums::messages::StickerSet::StickerSet(response) => {
            let tl::enums::StickerSet::StickerSet(set) = response.set;
            Ok(PackId::from_raw(set.id))
        }
        tl::enums::messages::StickerSet::NotModified => {
            bail!("Telegram returned no sticker set")
        }
    }
}

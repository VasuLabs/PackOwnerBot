use ferogram::tl;
use ferogram::update::IncomingMessage;

#[derive(Debug)]
pub enum Request {
    Welcome,
    Hint,
    Sticker(tl::enums::InputStickerSet),
    Ignore,
}

impl Request {
    pub fn from_message(message: &IncomingMessage, bot_username: Option<&str>) -> Self {
        if !matches!(message.raw, tl::enums::Message::Message(_)) {
            return Self::Ignore;
        }

        if let Some(command) = message.text().and_then(|text| text.strip_prefix('/')) {
            return Self::from_command(command, bot_username);
        }

        match message.document() {
            Some(document) => Self::from_attributes(document.raw.attributes),
            None if message.is_private() => Self::Hint,
            None => Self::Ignore,
        }
    }

    fn from_command(command: &str, bot_username: Option<&str>) -> Self {
        let head = command.split_whitespace().next().unwrap_or_default();
        let (name, target) = match head.split_once('@') {
            Some((name, target)) => (name, Some(target)),
            None => (head, None),
        };

        let addressed_elsewhere = target.is_some_and(|target| {
            !bot_username.is_some_and(|username| username.eq_ignore_ascii_case(target))
        });

        match name {
            "start" | "help" if !addressed_elsewhere => Self::Welcome,
            _ => Self::Ignore,
        }
    }

    fn from_attributes(attributes: Vec<tl::enums::DocumentAttribute>) -> Self {
        attributes
            .into_iter()
            .find_map(|attribute| match attribute {
                tl::enums::DocumentAttribute::Sticker(sticker) => Some(sticker.stickerset),
                _ => None,
            })
            .filter(|set| !matches!(set, tl::enums::InputStickerSet::Empty))
            .map_or(Self::Ignore, Self::Sticker)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOT: Option<&str> = Some("PackOwnerBot");

    fn sticker(stickerset: tl::enums::InputStickerSet) -> tl::enums::DocumentAttribute {
        tl::enums::DocumentAttribute::Sticker(tl::types::DocumentAttributeSticker {
            mask: false,
            alt: String::new(),
            stickerset,
            mask_coords: None,
        })
    }

    #[test]
    fn recognises_start_and_help() {
        for command in ["start", "help", "start payload", "help@packownerbot"] {
            assert!(
                matches!(Request::from_command(command, BOT), Request::Welcome),
                "{command}"
            );
        }
    }

    #[test]
    fn ignores_other_commands_and_other_bots() {
        for command in ["settings", "starting", "start@OtherBot", ""] {
            assert!(
                matches!(Request::from_command(command, BOT), Request::Ignore),
                "{command}"
            );
        }
    }

    #[test]
    fn picks_the_pack_from_a_sticker() {
        let set = tl::enums::InputStickerSet::ShortName(tl::types::InputStickerSetShortName {
            short_name: "pack".to_owned(),
        });

        let request = Request::from_attributes(vec![sticker(set)]);

        assert!(matches!(request, Request::Sticker(_)));
    }

    #[test]
    fn ignores_documents_without_a_pack() {
        let loose = vec![sticker(tl::enums::InputStickerSet::Empty)];

        assert!(matches!(Request::from_attributes(loose), Request::Ignore));
        assert!(matches!(
            Request::from_attributes(Vec::new()),
            Request::Ignore
        ));
    }
}

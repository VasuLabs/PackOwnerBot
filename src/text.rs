use crate::pack::PackId;

pub const START: &str = "━━━ ◈ <b>Find Pack's Owner</b> ◈ ━━━\n\n\
Send any <b>sticker</b> and I’ll tell you\n\
who created that sticker pack.\n\n\
🔗 <b>Source Code</b>:\n\
https://github.com/ankit-chaubey/PackOwnerBot";

pub const HINT: &str = "Send a <b>sticker</b> and I’ll tell you who created that sticker pack.";

pub const LOOKUP_FAILED: &str = "I could not read that sticker pack. Please try again later.";

pub fn pack_info(pack: PackId) -> String {
    let increment = pack
        .increment_id()
        .map_or_else(|| String::from("Unavailable"), |id| id.to_string());

    format!(
        "🧩 <b>Sticker Pack Info</b>\n\n\
         👤 <b>Creator ID:</b> <code>{creator}</code>\n\
         🆔 <b>Increment set ID:</b> <code>{increment}</code>",
        creator = pack.creator_id(),
    )
}

#[cfg(test)]
mod tests {
    use ferogram::parsers::parse_html;

    use super::*;

    #[test]
    fn renders_both_ids_as_plain_text() {
        let pack = PackId::from_raw((93_602_376_i64 << 32) | 2);

        let (plain, entities) = parse_html(&pack_info(pack));

        assert_eq!(
            plain,
            "🧩 Sticker Pack Info\n\n👤 Creator ID: 93602376\n🆔 Increment set ID: 2"
        );
        assert_eq!(entities.len(), 5);
    }

    #[test]
    fn renders_unavailable_when_increment_is_missing() {
        let pack = PackId::from_raw((7_i64 << 32) | 0x0100_0000);

        assert!(pack_info(pack).contains("<code>Unavailable</code>"));
    }

    #[test]
    fn welcome_message_keeps_its_line_breaks() {
        let (plain, _) = parse_html(START);

        assert!(plain.contains("tell you\nwho created"));
        assert!(plain.ends_with("https://github.com/ankit-chaubey/PackOwnerBot"));
    }
}

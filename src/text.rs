use std::fmt::Write as _;

use crate::pack::PackId;
use crate::profile::Profile;

pub const START: &str = "━━━ ◈ <b>Find Pack's Owner</b> ◈ ━━━\n\n\
Send any <b>sticker</b>, and I’ll tell you the User ID of the person who created that sticker pack. 🔍\n\n\
Join: @VasuLabs\n\n\
🔗 <b>Source Code</b>:\n\
https://github.com/VasuLabs/PackOwnerBot";

const ASK: &str = "👀 Want to find the username associated with this user ID?\n\n\
<blockquote>Try asking these bots. They might be able to identify the user.</blockquote>";

pub const HINT: &str = "Send a <b>sticker</b> and I’ll tell you who created that sticker pack.";

pub const LOOKUP_FAILED: &str = "I could not read that sticker pack. Please try again later.";

pub fn pack_info(pack: PackId, profile: &Profile) -> String {
    let increment = pack
        .increment_id()
        .map_or_else(|| String::from("Unavailable"), |id| id.to_string());

    let mut info = format!(
        "🧩 <b>Sticker Pack Info</b>\n\n\
         👤 <b>Creator ID:</b> <code>{creator}</code>\n\
         🆔 <b>Increment set ID:</b> <code>{increment}</code>",
        creator = pack.creator_id(),
    );
    for (label, value) in [
        ("👦 <b>Name:</b>", &profile.name),
        ("🌐 <b>Username:</b>", &profile.username),
    ] {
        if let Some(value) = value {
            let _ = write!(info, "\n{label} {}", escape(value));
        }
    }
    if profile.username.is_none() {
        info.push_str("\n\n");
        info.push_str(ASK);
    }
    info
}

fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

#[cfg(test)]
mod tests {
    use ferogram::parsers::parse_html;

    use super::*;

    #[test]
    fn renders_both_ids_as_plain_text() {
        let pack = PackId::from_raw((93_602_376_i64 << 32) | 2);

        let (plain, entities) = parse_html(&pack_info(pack, &Profile::default()));

        assert!(plain.starts_with(
            "🧩 Sticker Pack Info\n\n👤 Creator ID: 93602376\n🆔 Increment set ID: 2"
        ));
        assert!(plain.ends_with("identify the user."));
        assert!(
            entities
                .iter()
                .any(|e| matches!(e, ferogram::tl::enums::MessageEntity::Blockquote(_)))
        );
    }

    #[test]
    fn hides_the_prompt_when_username_is_known() {
        let profile = Profile {
            name: Some("AnKiT".to_owned()),
            username: Some("@ankify".to_owned()),
        };

        let info = pack_info(PackId::from_raw(1 << 32), &profile);

        assert!(info.ends_with("@ankify"));
        assert!(!info.contains("blockquote"));
    }

    #[test]
    fn renders_unavailable_when_increment_is_missing() {
        let pack = PackId::from_raw((7_i64 << 32) | 0x0100_0000);

        assert!(pack_info(pack, &Profile::default()).contains("<code>Unavailable</code>"));
    }

    #[test]
    fn welcome_message_keeps_its_line_breaks() {
        let (plain, _) = parse_html(START);

        assert!(plain.contains("Join: @VasuLabs"));
        assert!(plain.ends_with("https://github.com/VasuLabs/PackOwnerBot"));
    }
}

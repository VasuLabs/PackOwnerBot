use ferogram::{Client, tl};

#[derive(Debug, Default)]
pub struct Profile {
    pub name: Option<String>,
    pub username: Option<String>,
}

pub async fn fetch(client: &Client, id: u64) -> Profile {
    let Ok(id) = i64::try_from(id) else {
        return Profile::default();
    };
    let users = client
        .get_users_by_id(&[id])
        .await
        .inspect_err(|error| tracing::debug!(%error, "creator profile unavailable"));
    let Some(user) = users
        .ok()
        .and_then(|users| users.into_iter().flatten().next())
    else {
        return Profile::default();
    };
    let tl::enums::User::User(user) = user.raw else {
        return Profile::default();
    };
    let name = [user.first_name, user.last_name]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" ");
    Profile {
        name: (!name.is_empty()).then_some(name),
        username: user.username.map(|username| format!("@{username}")),
    }
}

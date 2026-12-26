use gtk::glib;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub enum Presence {
    #[default]
    Offline,
    Online,
    InStudio,
    Playing {
        game: String,
        place_id: Option<u64>,
        job_id: Option<String>,
    },
}

impl Presence {
    pub fn is_online(&self) -> bool {
        *self != Self::Offline
    }

    pub fn label(&self) -> &str {
        match self {
            Self::Offline => "Offline",
            Self::Online => "Online",
            Self::InStudio => "In Studio",
            Self::Playing { game, .. } if game.is_empty() => "Playing",
            Self::Playing { game, .. } => game,
        }
    }

    pub fn server(&self) -> Option<(u64, &str)> {
        match self {
            Self::Playing {
                place_id: Some(place_id),
                job_id: Some(job_id),
                ..
            } => Some((*place_id, job_id)),
            _ => None,
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Friendship {
    #[default]
    Stranger,
    RequestSent,
    RequestReceived,
    Friend,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Person {
    pub id: u64,
    pub name: String,
    pub display_name: String,
    pub is_verified: bool,
    pub friendship: Friendship,
    pub presence: Presence,
    pub headshot_url: String,
    pub avatar_url: String,
}

#[derive(Debug, Default, Clone, PartialEq, Eq, glib::Boxed)]
#[boxed_type(name = "XylarBloxRobloxPeople")]
pub struct RobloxPeople {
    pub me: Person,
    pub robux: Option<u64>,
    pub friends: Vec<Person>,
    pub friend_count: usize,
    pub requests: Vec<Person>,
}

impl RobloxPeople {
    pub fn is_loaded(&self) -> bool {
        self.me.id != 0
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq, glib::Boxed)]
#[boxed_type(name = "XylarBloxCurrentServer")]
pub struct CurrentServer {
    pub place_id: u64,
    pub job_id: String,
}

impl CurrentServer {
    pub fn is_joined(&self) -> bool {
        self.place_id != 0
    }

    pub fn invite_link(&self) -> String {
        format!(
            "https://www.roblox.com/games/start?placeId={}&gameInstanceId={}",
            self.place_id, self.job_id
        )
    }
}

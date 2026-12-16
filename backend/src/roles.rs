use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Seeker,
    Owner,
    Admin,
}

impl Role {
    pub(crate) fn from_provider(value: &str) -> Option<Self> {
        match value {
            "seeker" => Some(Self::Seeker),
            "owner" => Some(Self::Owner),
            "admin" => Some(Self::Admin),
            _ => None,
        }
    }

    // The resource owner must come from a trusted lookup, never a form field.
    pub fn can_edit_listing(self, actor: &str, owner: &str) -> bool {
        self == Self::Owner && !actor.is_empty() && actor == owner
    }
    pub fn can_edit_saved_search(self, actor: &str, seeker: &str) -> bool {
        self == Self::Seeker && !actor.is_empty() && actor == seeker
    }
}

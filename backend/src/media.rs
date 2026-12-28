use crate::roles::Role;

pub const MAX_BYTES: usize = 10_000_000;
#[derive(Debug, PartialEq)]
pub enum Error {
    Forbidden,
    InvalidKey,
    TooLarge,
    InvalidImage,
}

pub struct Listing<'a> {
    pub owner: &'a str,
    pub id: &'a str,
}

impl Listing<'_> {
    // Load owner and id from the listing record. The client cannot choose a storage path.
    pub fn key(&self, actor: &str, role: Role, media_id: &str) -> Result<String, Error> {
        if !role.can_edit_listing(actor, self.owner) {
            return Err(Error::Forbidden);
        }
        for part in [self.owner, self.id, media_id] {
            if part.is_empty()
                || part.len() > 64
                || !part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
            {
                return Err(Error::InvalidKey);
            }
        }
        Ok(format!(
            "listings/{}/{}/{}.jpg",
            self.owner, self.id, media_id
        ))
    }
    pub fn validate_size(len: usize) -> Result<(), Error> {
        if len > MAX_BYTES {
            return Err(Error::TooLarge);
        }
        Ok(())
    }
}

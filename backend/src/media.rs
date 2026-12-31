use crate::roles::Role;
use image::{ImageFormat, ImageReader, Limits, codecs::jpeg::JpegEncoder};
use std::io::Cursor;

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
    pub fn prepare(
        &self,
        actor: &str,
        role: Role,
        media_id: &str,
        data: &[u8],
    ) -> Result<(String, Vec<u8>), Error> {
        let key = self.key(actor, role, media_id)?;
        if data.len() > MAX_BYTES {
            return Err(Error::TooLarge);
        }
        let mut reader = ImageReader::new(Cursor::new(data))
            .with_guessed_format()
            .map_err(|_| Error::InvalidImage)?;
        if !matches!(reader.format(), Some(ImageFormat::Jpeg | ImageFormat::Png)) {
            return Err(Error::InvalidImage);
        }
        let mut limits = Limits::default();
        limits.max_image_width = Some(6000);
        limits.max_image_height = Some(6000);
        limits.max_alloc = Some(96 * 1024 * 1024);
        reader.limits(limits);
        use image::{DynamicImage, ImageDecoder};
        let mut decoder = reader.into_decoder().map_err(|_| Error::InvalidImage)?;
        let orientation = decoder.orientation().map_err(|_| Error::InvalidImage)?;
        let mut img = DynamicImage::from_decoder(decoder).map_err(|_| Error::InvalidImage)?;
        img.apply_orientation(orientation);
        if img.width() > 1600 || img.height() > 1600 {
            img = img.thumbnail(1600, 1600)
        }
        let mut output = Vec::new();
        JpegEncoder::new_with_quality(&mut output, 82)
            .encode_image(&img.to_rgb8())
            .map_err(|_| Error::InvalidImage)?;
        if output.len() > MAX_BYTES {
            return Err(Error::TooLarge);
        }
        Ok((key, output))
    }
    // Dry run only. Recheck references in storage before deleting any objects.
    pub fn orphan_candidates(
        &self,
        actor: &str,
        role: Role,
        stored: &[&str],
        linked: &[&str],
    ) -> Result<Vec<String>, Error> {
        stored
            .iter()
            .filter(|id| !linked.contains(id))
            .map(|id| self.key(actor, role, id))
            .collect()
    }
}

use bodima::{
    media::{Error, Listing, MAX_BYTES},
    roles::Role::*,
};
use image::{RgbImage, codecs::jpeg::JpegEncoder};
const L: Listing = Listing {
    owner: "a",
    id: "unit-1",
};
#[test]
fn png_converts_to_jpeg_and_oversized_dimensions_fail() {
    for (width, allowed) in [(32, true), (6001, false)] {
        let mut png = std::io::Cursor::new(Vec::new());
        RgbImage::new(width, 10)
            .write_to(&mut png, image::ImageFormat::Png)
            .unwrap();
        let result = L.prepare("a", Owner, "1", png.get_ref());
        if allowed {
            let (_, data) = result.unwrap();
            assert_eq!(
                image::guess_format(&data).unwrap(),
                image::ImageFormat::Jpeg
            );
        } else {
            assert_eq!(result, Err(Error::InvalidImage));
        }
    }
}
#[test]
fn invalid_inputs_and_owners() {
    assert_eq!(L.key("b", Owner, "1"), Err(Error::Forbidden));
    assert_eq!(L.key("a", Seeker, "1"), Err(Error::Forbidden));
    assert_eq!(L.key("a", Owner, "../x"), Err(Error::InvalidKey));
    assert_eq!(
        L.prepare("a", Owner, "1", b"fake"),
        Err(Error::InvalidImage)
    );
    assert_eq!(
        L.prepare("a", Owner, "1", &vec![0; MAX_BYTES + 1]),
        Err(Error::TooLarge)
    );
    assert_eq!(
        L.prepare("a", Owner, "1", &vec![0; MAX_BYTES]),
        Err(Error::InvalidImage)
    );
}
#[test]
fn resize_and_strip_metadata() {
    let mut bytes = Vec::new();
    JpegEncoder::new(&mut bytes)
        .encode_image(&RgbImage::new(1800, 180))
        .unwrap();
    let tag = b"Exif\0\0GPS-test";
    let mut app = vec![255, 225, 0, (tag.len() + 2) as u8];
    app.extend(tag);
    bytes.splice(2..2, app);
    let (key, data) = L.prepare("a", Owner, "img", &bytes).unwrap();
    assert_eq!(key, "listings/a/unit-1/img.jpg");
    assert_eq!(image::load_from_memory(&data).unwrap().width(), 1600);
    assert!(!data.windows(4).any(|w| w == b"Exif"));
}
#[test]
fn cleanup_only_identifies_unlinked_files() {
    assert_eq!(
        L.orphan_candidates("a", Owner, &["1", "2"], &["2"])
            .unwrap(),
        ["listings/a/unit-1/1.jpg"]
    );
    assert_eq!(
        L.orphan_candidates("b", Owner, &["1"], &[]),
        Err(Error::Forbidden)
    );
}

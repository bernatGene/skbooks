use std::{
    fs,
    io::Cursor,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

use image::{DynamicImage, ImageDecoder, ImageReader, codecs::jpeg::JpegEncoder};
use rusqlite::{Connection, params};

use crate::{
    db::Db,
    error::{AppError, AppResult},
};

const MAX_SIDE: u32 = 600;
const JPEG_QUALITY: u8 = 85;

/// The folder with the cover files. The database only stores their names.
#[derive(Clone)]
pub struct Covers(PathBuf);

impl Covers {
    pub fn open(folder: PathBuf) -> std::io::Result<Self> {
        fs::create_dir_all(&folder)?;
        Ok(Self(folder))
    }

    /// Shrinks and stores an image as the cover of a book, replacing the one it had.
    pub async fn set(&self, db: &Db, book_id: i32, image: Vec<u8>) -> AppResult<()> {
        let jpeg = tauri::async_runtime::spawn_blocking(move || shrink(&image))
            .await
            .expect("image task panicked")?;
        let covers = self.clone();
        let old = db
            .run(move |conn| {
                let old = current(conn, book_id)?;
                let name = new_name(book_id);
                fs::write(covers.0.join(&name), jpeg)?;
                save(conn, book_id, &name).inspect_err(|_| covers.remove(&name))?;
                Ok(old)
            })
            .await?;
        old.iter().for_each(|name| self.remove(name));
        Ok(())
    }

    /// A file left behind is harmless, so failing to delete one is only logged.
    pub fn remove(&self, name: &str) {
        let _ = fs::remove_file(self.0.join(name))
            .inspect_err(|error| log::warn!("could not delete cover {name}: {error}"));
    }
}

fn current(conn: &Connection, book_id: i32) -> AppResult<Option<String>> {
    Ok(
        conn.query_row("SELECT cover FROM book WHERE id = ?1", [book_id], |row| {
            row.get(0)
        })?,
    )
}

fn save(conn: &Connection, book_id: i32, name: &str) -> AppResult<()> {
    conn.execute(
        "UPDATE book SET cover = ?2, updated_at = datetime('now'),
             field_sources = json_set(field_sources, '$.cover', 'manual')
         WHERE id = ?1",
        params![book_id, name],
    )?;
    Ok(())
}

/// Different every time, or the webview would keep showing the cached old cover.
fn new_name(book_id: i32) -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    format!("{book_id}-{}.jpg", now.as_nanos())
}

fn shrink(bytes: &[u8]) -> AppResult<Vec<u8>> {
    let mut decoder = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()?
        .into_decoder()?;
    let orientation = decoder.orientation()?;
    let mut image = DynamicImage::from_decoder(decoder)?;
    image.apply_orientation(orientation);
    if image.width().max(image.height()) > MAX_SIDE {
        image = image.resize(MAX_SIDE, MAX_SIDE, image::imageops::FilterType::Lanczos3);
    }

    let mut jpeg = vec![];
    image
        .to_rgb8()
        .write_with_encoder(JpegEncoder::new_with_quality(&mut jpeg, JPEG_QUALITY))?;
    Ok(jpeg)
}

impl From<image::ImageError> for AppError {
    fn from(error: image::ImageError) -> Self {
        log::warn!("could not read image: {error}");
        Self::InvalidImage
    }
}

#[cfg(test)]
mod tests {
    use tauri::async_runtime::block_on;

    use image::ImageFormat;

    use super::*;

    fn png(width: u32, height: u32) -> Vec<u8> {
        let mut bytes = Cursor::new(vec![]);
        DynamicImage::new_rgba8(width, height)
            .write_to(&mut bytes, ImageFormat::Png)
            .unwrap();
        bytes.into_inner()
    }

    fn size(jpeg: &[u8]) -> (u32, u32) {
        let image = image::load_from_memory_with_format(jpeg, ImageFormat::Jpeg).unwrap();
        (image.width(), image.height())
    }

    #[test]
    fn shrinks_large_images_only() {
        assert_eq!(size(&shrink(&png(1200, 1800)).unwrap()), (400, 600));
        assert_eq!(size(&shrink(&png(120, 180)).unwrap()), (120, 180));
        assert_eq!(shrink(b"not an image"), Err(AppError::InvalidImage));
    }

    #[test]
    fn replacing_a_cover_leaves_one_file_and_survives_reopening() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("covers");
        let files = || -> Vec<String> {
            fs::read_dir(&folder)
                .unwrap()
                .map(|f| f.unwrap().file_name().into_string().unwrap())
                .collect()
        };
        let open = || Db::open(&dir.path().join("library.db")).unwrap();
        let covers = Covers::open(folder.clone()).unwrap();

        block_on(async {
            let db = open();
            db.run(|conn| Ok(conn.execute("INSERT INTO book (id, title) VALUES (1, 'A')", [])?))
                .await
                .unwrap();
            covers.set(&db, 1, png(20, 30)).await.unwrap();
            let first = files();
            covers.set(&db, 1, png(30, 40)).await.unwrap();
            assert_ne!(files(), first);

            let kept = files();
            assert_eq!(
                covers.set(&db, 1, vec![1]).await,
                Err(AppError::InvalidImage)
            );
            assert_eq!(covers.set(&db, 9, png(1, 1)).await, Err(AppError::NotFound));
            assert_eq!(files(), kept);

            drop(db);
            let cover = open().run(|conn| current(conn, 1)).await.unwrap();
            assert_eq!(files(), [cover.unwrap()]);
        });
    }
}

use actix_web::web::Json;
use googlebooks_rs::{GoogleBooks, queries::VolumeQuery};
use serde::Serialize;

use crate::error::Error;

#[derive(Serialize, Debug)]
pub struct Book {
    title: String,
    subtitle: Option<String>,
    authors: Option<Vec<String>>,
    image_link: Option<String>,
}

#[derive(Clone)]
pub struct BookHandler {
    api_client: GoogleBooks,
}

impl BookHandler {
    pub fn new(api_key: String) -> BookHandler {
        BookHandler {
            api_client: GoogleBooks::new(Some(api_key)),
        }
    }

    pub async fn get_isbn(&self, isbn: String) -> Result<Json<Book>, Error> {
        log::debug!("Fetching book for ISBN: {isbn}");

        let query = VolumeQuery::isbn(isbn);
        let resp = self.api_client.search(query).await?;

        let items = &resp.items.unwrap();
        let item = items.first().unwrap();
        let info = &item.volume_info;

        Ok(Json(Book {
            title: info.title.clone(),
            authors: info.authors.clone(),
            subtitle: info.subtitle.clone(),
            image_link: info
                .image_links
                .as_ref()
                .iter()
                .filter_map(|link| link.thumbnail.clone().or(link.small_thumbnail.clone()))
                .next(),
        }))
    }
}

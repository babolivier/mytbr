use std::io;

use actix_web::{
    App, HttpServer,
    web::{self, Data, Json, Path},
};

use crate::{
    book_handler::{Book, BookHandler},
    error::Error,
};

async fn get_isbn(handler: Data<BookHandler>, isbn: Path<String>) -> Result<Json<Book>, Error> {
    let isbn = isbn.into_inner();
    handler.get_isbn(isbn).await
}

pub async fn run_http_server(handler: BookHandler) -> io::Result<()> {
    HttpServer::new(move || {
        App::new()
            .app_data(Data::new(handler.clone()))
            .service(web::resource("/isbn/{isbn}").get(get_isbn))
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}

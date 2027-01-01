use std::env;

use actix_web::{App, HttpResponse, HttpServer, web};
use engine::{api::routes, services::messaging::whatsapp::WaMsg};

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenvy::dotenv().ok();

    let port = env::var("PORT").expect("PORT env should be present");

    let wa = web::Data::new(WaMsg::init());

    HttpServer::new(move || {
        App::new()
            .app_data(wa.clone())
            .route("/", web::get().to(HttpResponse::Ok))
            .configure(routes::configure)
    })
    .bind(("127.0.0.1", port.parse().expect("PORT should be a number")))?
    .run()
    .await
}

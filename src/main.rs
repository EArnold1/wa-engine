use actix_web::{App, HttpResponse, HttpServer, web};
use engine::{
    api::routes,
    config::Env,
    services::{menu::MenuService, messaging::whatsapp::WaMsg},
};

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let env = web::Data::new(Env::init());
    let wa = web::Data::new(WaMsg::new(&env));
    let menu = web::Data::new(MenuService::new());
    let port = env.port;

    HttpServer::new(move || {
        App::new()
            .app_data(env.clone())
            .app_data(wa.clone())
            .app_data(menu.clone())
            .route("/", web::get().to(HttpResponse::Ok))
            .configure(routes::configure)
    })
    .bind(("127.0.0.1", port))?
    .run()
    .await
}

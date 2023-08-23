mod actors;
mod api;
mod db;
mod middleware;
mod models;
mod services;
mod types;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv::dotenv().ok();

    std::env::set_var("RUST_LOG", "debug");

    let secret_key = actix_web::cookie::Key::from(
        std::env::var("REGIS_SECRET_KEY")
            .expect("Error retrieving the database url")
            .as_bytes(),
    );

    let redis_connection_string =
        std::env::var("REDIS_CONNECTION_STRING").expect("Error retrieving the session url");
    let redis_store = actix_session::storage::RedisSessionStore::new(redis_connection_string)
        .await
        .unwrap();

    let db_url = std::env::var("DATABASE_URL").expect("Error retrieving the database url");
    let pool = db::connection::get_pool(&db_url);
    let db_addr = actix::SyncArbiter::start(5, move || actors::db::DbActor(pool.clone()));

    let app_state = actix_web::web::Data::new(actors::AppState {
        db: db_addr.clone(),
    });

    println!("Server started");

    actix_web::HttpServer::new(move || {
        actix_web::App::new()
            .wrap(middleware::ChackLogin)
            .wrap(
                actix_session::SessionMiddleware::builder(redis_store.clone(), secret_key.clone())
                    .session_lifecycle(
                        actix_session::config::PersistentSession::default().session_ttl(
                            actix_web::cookie::time::Duration::seconds(
                                chrono::Duration::weeks(1).num_seconds(),
                            ),
                        ),
                    )
                    .build(),
            )
            .service(api::agencia::atualizar)
            .service(api::agencia::criar)
            .service(api::agencia::listar)
            .service(api::agencia::pegar)
            .service(api::autenticacao::entrar)
            .service(api::autenticacao::estou_logado)
            .service(api::autenticacao::sair)
            .service(api::banco::atualizar)
            .service(api::banco::criar)
            .service(api::banco::listar)
            .service(api::banco::pegar)
            .service(api::caixa::atualizar)
            .service(api::caixa::criar)
            .service(api::caixa::listar)
            .service(api::caixa::pegar)
            .service(api::caixa::selecionar)
            .service(api::centro_custo::criar)
            .service(api::centro_custo::listar)
            .service(api::conta::criar)
            .service(api::conta::listar)
            .service(api::estado::criar)
            .service(api::estado::listar)
            .service(api::fazenda::criar)
            .service(api::fazenda::listar)
            .service(api::fazenda::pegar)
            .service(api::operacao::criar)
            .service(api::operacao::listar)
            .service(api::produto::atualizar)
            .service(api::produto::criar)
            .service(api::produto::listar)
            .service(api::produto::pegar)
            .service(api::safra::criar)
            .service(api::safra::listar)
            .service(api::safra::pegar)
            .service(api::tipo::atualizar)
            .service(api::tipo::criar)
            .service(api::tipo::listar)
            .service(api::tipo::pegar)
            .service(api::usuario::atualizar)
            .service(api::usuario::criar)
            .service(api::usuario::inativar)
            .service(api::usuario::listar_configuracoes)
            .service(api::usuario::listar)
            .service(api::usuario::pegar)
            .service(api::usuario::salvar_configuracao)
            .app_data(app_state.clone())
    })
    .bind(("0.0.0.0", 8080))?
    .run()
    .await
}

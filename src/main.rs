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

    println!("Redis OK!");

    let db_url = std::env::var("DATABASE_URL").expect("Error retrieving the database url");
    let pool = db::connection::get_pool(&db_url);
    let db_addr = actix::SyncArbiter::start(5, move || actors::db::DbActor(pool.clone()));

    println!("Postgres OK!");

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
            .service(api::pessoa::listar)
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
            .service(api::centro_custo::criar)
            .service(api::centro_custo::pegar)
            .service(api::centro_custo::atualizar)
            .service(api::centro_custo::deletar)
            .service(api::centro_custo::listar)
            .service(api::cliente_fornecedor::criar)
            .service(api::cliente_fornecedor::pegar)
            .service(api::cliente_fornecedor::paginate)
            .service(api::cliente_fornecedor::listar)
            .service(api::conta::criar)
            .service(api::conta::pegar)
            .service(api::conta::atualizar)
            .service(api::conta::deletar)
            .service(api::conta::listar)
            .service(api::contas_pagar::criar)
            .service(api::contas_pagar::listar)
            .service(api::contas_pagar::pegar)
            .service(api::contas_pagar::criar_com_movimentacao_estoque)
            .service(api::contas_pagar::listar_hists)
            .service(api::contas_pagar::baixar)
            .service(api::contas_pagar::estornar)
            .service(api::contas_receber::criar)
            .service(api::contas_receber::listar)
            .service(api::contas_receber::pegar)
            .service(api::contas_receber::criar_com_movimentacao_estoque)
            .service(api::contas_receber::listar_hists)
            .service(api::contas_receber::baixar)
            .service(api::contas_receber::estornar)
            .service(api::estado::criar)
            .service(api::estado::listar)
            .service(api::estoque::atualizar)
            .service(api::estoque::criar)
            .service(api::estoque::listar)
            .service(api::estoque::pegar)
            .service(api::estoque::deletar)
            .service(api::estoque_movimentacao::paginate)
            .service(api::estoque_movimentacao::pegar)
            .service(api::estoque_movimentacao::criar)
            .service(api::estoque_movimentacao::atualizar)
            .service(api::estoque_movimentacao::deletar)
            .service(api::fazenda_responsavel::pegar)
            .service(api::fazenda_responsavel::listar)
            .service(api::fazenda_responsavel::criar)
            .service(api::fazenda_responsavel::atualizar)
            .service(api::fazenda::criar)
            .service(api::fazenda::atualizar)
            .service(api::fazenda::listar)
            .service(api::fazenda::pegar)
            .service(api::fazenda::deletar)
            .service(api::pratica_agricola::listar)
            .service(api::pratica_agricola::pegar)
            .service(api::produto::listar_unidade_medidas)
            .service(api::produto::atualizar)
            .service(api::produto::criar)
            .service(api::produto::deletar)
            .service(api::produto::paginate)
            .service(api::produto::listar)
            .service(api::produto::listar_tipos)
            .service(api::produto::pegar)
            .service(api::produto_valor::pegar)
            .service(api::produto_valor::criar)
            .service(api::produto_valor::listar)
            .service(api::produto_valor::atualizar)
            .service(api::produto_valor::deletar)
            .service(api::produto::listar_para_plantar)
            .service(api::produto::listar_para_utilizar_safra)
            .service(api::produto::pegar_melhor_eficiencia)
            .service(api::safra::listar_sistemas_manejo)
            .service(api::safra::listar_periodo_agricolas)
            .service(api::safra::criar)
            .service(api::safra::atualizar)
            .service(api::safra::paginate)
            .service(api::safra::pegar)
            .service(api::safra::pegar_uso_produto)
            .service(api::safra::atualizar_uso_produto)
            .service(api::safra::deletar_uso_produto)
            .service(api::safra::registrar_uso_produto)
            .service(api::safra::listar_contagem_uso_produto_por_periodo_agricola)
            .service(api::safra::listar_produtos_usados_atravez_da_pratica_agricola)
            .service(api::safra::registrar_resultado)
            .service(api::tipo::atualizar)
            .service(api::tipo::criar)
            .service(api::tipo::listar)
            .service(api::tipo::pegar)
            .service(api::tipo::inativar)
            .service(api::tipo::caminho_arquivo)
            .service(api::usuario::atualizar)
            .service(api::usuario::criar)
            .service(api::usuario::inativar)
            .service(api::usuario::listar_configuracoes)
            .service(api::usuario::listar)
            .service(api::usuario::pegar)
            .service(api::usuario::salvar_configuracao)
            .service(api::municipio::criar)
            .service(api::municipio::pegar)
            .service(api::municipio::atualizar)
            .service(api::municipio::paginate)
            .service(api::estado::criar)
            .service(api::estado::pegar)
            .service(api::estado::atualizar)
            .service(api::estado::listar)
            .service(
                actix_files::Files::new("/static", "./static")
                    .show_files_listing()
                    .use_last_modified(true),
            )
            .app_data(app_state.clone())
    })
    .bind(("0.0.0.0", 8080))?
    .run()
    .await
}

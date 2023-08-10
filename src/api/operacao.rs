use actix_session::Session;
use actix_web::{get, post, web, web::Data, HttpResponse, Responder};
use serde::Deserialize;

use crate::actors::AppState;

use crate::actors::operacao::{Criar as OperacaoCriar, Listar as OperacaoListar};

#[derive(Deserialize)]
struct InfoNova {
    operacao_origem_id: Option<i32>,
    forma_gerar_numeracao_id: i32,
    nome: String,
    integrar_financeiro: Option<bool>,
    invisivel: Option<bool>,
    gerar_historico: Option<bool>,
}

// ResType: Operacao
#[post("/operacao")]
async fn criar(
    session: Session,
    info: web::Json<InfoNova>,
    state: Data<AppState>,
) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(OperacaoCriar {
            operacao_origem_id: info.operacao_origem_id,
            entidade_id: crate::api::pegar_entidade_id_sessao(&session),
            forma_gerar_numeracao_id: info.forma_gerar_numeracao_id,
            nome: info.nome.clone(),
            integrar_financeiro: info.integrar_financeiro,
            invisivel: info.invisivel,
            gerar_historico: info.gerar_historico,
        })
        .await
    {
        Ok(Ok(operacao)) => HttpResponse::Ok().json(operacao),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: Vec<Operacao>
#[get("/operacoes")]
async fn listar(state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db.send(OperacaoListar {}).await {
        Ok(Ok(operacoes)) => HttpResponse::Ok().json(operacoes),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

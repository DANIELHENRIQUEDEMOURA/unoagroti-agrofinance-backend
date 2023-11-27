use actix_web::{get, post, put, web, web::Data, HttpResponse, Responder};
use serde::Deserialize;

use crate::actors::AppState;

use crate::actors::pessoa_fisica::Atualizar as PessoaFisicaAtualizar;
use crate::actors::pessoa_fisica::Criar as PessoaFisicaCriar;
use crate::actors::pessoa_fisica::Listar as PessoaFisicaListar;
use crate::actors::pessoa_fisica::Pegar as PessoaFisicaPegar;

#[derive(Deserialize)]
struct InfoNovo {
    nome: String,
    sobrenome: String,
    cpf: String,
}

#[derive(Deserialize)]
struct InfoAtualizar {
    pessoa_id: i32,
    nome: String,
    sobrenome: String,
    cpf: String,
}

// ResType: PessoaFisicaFE
#[post("/fazenda/responsavel")]
async fn criar(info: web::Json<InfoNovo>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    crate::api_match_action_default!(
        db.send(PessoaFisicaCriar {
            nome: info.nome.clone(),
            sobrenome: info.sobrenome.clone(),
            cpf: info.cpf.clone(),
        })
        .await
    )
}

// ResType: PessoaFisicaFE
#[put("/fazenda/responsavel")]
async fn atualizar(info: web::Json<InfoAtualizar>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    crate::api_match_action_default!(
        db.send(PessoaFisicaAtualizar {
            pessoa_id: info.pessoa_id,
            nome: info.nome.clone(),
            sobrenome: info.sobrenome.clone(),
            cpf: info.cpf.clone(),
        })
        .await
    )
}

// ResType: PessoaFisicaFE
#[get("/fazenda/responsavel/{pessoa_fisica_id}")]
async fn pegar(pessoa_fisica_id: web::Path<i32>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(PessoaFisicaPegar {
            id: *pessoa_fisica_id,
        })
        .await
    {
        Ok(Ok(pessoa)) => HttpResponse::Ok().json(pessoa),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: Vec<PessoaFisicaFE>
#[get("/fazenda/responsaveis")]
async fn listar(state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db.send(PessoaFisicaListar {}).await {
        Ok(Ok(pessoas)) => HttpResponse::Ok().json(pessoas),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

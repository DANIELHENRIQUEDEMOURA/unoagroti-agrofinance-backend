use actix_web::{delete, get, post, put, web, web::Data, HttpResponse, Responder};
use serde::Deserialize;

use crate::actors::AppState;

use crate::actors::tipo::Atualizar as TipoAtualizar;
use crate::actors::tipo::Criar as TipoCriar;
use crate::actors::tipo::Inativar as TipoInativar;
use crate::actors::tipo::ListarTodos as TipoListarTodos;
use crate::actors::tipo::Pegar as TipoPegar;

#[derive(Deserialize)]
struct InfoNovo {
    tipo: String,
    nome: String,
    descricao: Option<String>,
    caminho_arquivo: Option<String>,
    chave: Option<String>,
    ordem: Option<i32>,
}

#[derive(Deserialize)]
struct InfoAtualizar {
    id: i32,
    tipo: String,
    nome: String,
    descricao: Option<String>,
    caminho_arquivo: Option<String>,
    chave: Option<String>,
    ordem: Option<i32>,
}

// ResType: Tipo
#[post("/tipo")]
async fn criar(info: web::Json<InfoNovo>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    let tipo = info.tipo.clone();
    let nome = info.nome.clone();
    let descricao = info.descricao.clone();
    let caminho_arquivo = info.caminho_arquivo.clone();
    let chave = info.chave.clone();

    match db
        .send(TipoCriar {
            tipo,
            nome,
            descricao,
            caminho_arquivo,
            chave,
            ordem: info.ordem,
        })
        .await
    {
        Ok(Ok(tipo)) => HttpResponse::Ok().json(tipo),
        Ok(Err(error)) => HttpResponse::BadRequest().json(format!("{}", error)),
        Err(_) => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: Tipo
#[get("/tipo/{id}")]
async fn pegar(id: web::Path<i32>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db.send(TipoPegar { id: *id }).await {
        Ok(Ok(tipo)) => HttpResponse::Ok().json(tipo),
        Ok(Err(error)) => HttpResponse::BadRequest().json(format!("{}", error)),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: Tipo
#[put("/tipo")]
async fn atualizar(info: web::Json<InfoAtualizar>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    let tipo = info.tipo.clone();
    let nome = info.nome.clone();
    let descricao = info.descricao.clone();
    let caminho_arquivo = info.caminho_arquivo.clone();
    let chave = info.chave.clone();

    match db
        .send(TipoAtualizar {
            id: info.id,
            tipo,
            nome,
            descricao,
            caminho_arquivo,
            chave,
            ordem: info.ordem,
        })
        .await
    {
        Ok(Ok(tipo)) => HttpResponse::Ok().json(tipo),
        Ok(Err(error)) => HttpResponse::BadRequest().json(format!("{}", error)),
        Err(_) => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: Tipo
#[delete("/tipo/{id}")]
async fn inativar(id: web::Path<i32>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db.send(TipoInativar { id: *id }).await {
        Ok(Ok(tipo)) => HttpResponse::Ok().json(tipo),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: Vec<Tipo>
#[get("/tipos")]
async fn listar(state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db.send(TipoListarTodos {}).await {
        Ok(Ok(tipos)) => HttpResponse::Ok().json(tipos),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

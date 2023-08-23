use actix_web::{get, post, put, web, web::Data, HttpResponse, Responder};
use serde::Deserialize;

use crate::actors::AppState;

use crate::actors::produto::{
    Atualizar as ProdutoAtualizar, Criar as ProdutoCriar, Listar as ProdutosListar,
    Pegar as ProdutoPegar,
};

#[derive(Deserialize)]
struct InfoNovo {
    tipo_id: i32,
    nome: String,
    descricao: Option<String>,
    quantidade: i32,
    unidade_medida: String,
}

#[derive(Deserialize)]
struct InfoPegar {
    id: i32,
}

#[derive(Deserialize)]
struct InfoAtualizar {
    id: i32,
    tipo_id: i32,
    nome: String,
    descricao: Option<String>,
    quantidade: i32,
    unidade_medida: String,
}

// ResType: Produto
#[post("/produto")]
async fn criar(info: web::Json<InfoNovo>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(ProdutoCriar {
            tipo_id: info.tipo_id,
            nome: info.nome.clone(),
            descricao: info.descricao.clone(),
            quantidade: info.quantidade.clone(),
            unidade_medida: info.unidade_medida.clone(),
        })
        .await
    {
        Ok(Ok(produto)) => HttpResponse::Ok().json(produto),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: Produto
#[get("/produto/{id}")]
async fn pegar(path: web::Path<InfoPegar>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db.send(ProdutoPegar { id: path.id }).await {
        Ok(Ok(produto)) => HttpResponse::Ok().json(produto),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: Produto
#[put("/produto")]
async fn atualizar(info: web::Json<InfoAtualizar>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(ProdutoAtualizar {
            id: info.id,
            tipo_id: info.tipo_id,
            nome: info.nome.clone(),
            descricao: info.descricao.clone(),
            quantidade: info.quantidade.clone(),
            unidade_medida: info.unidade_medida.clone(),
        })
        .await
    {
        Ok(Ok(produto)) => HttpResponse::Ok().json(produto),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: Vec<Produto>
#[get("/produtos")]
async fn listar(state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db.send(ProdutosListar {}).await {
        Ok(Ok(produtos)) => HttpResponse::Ok().json(produtos),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

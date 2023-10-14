use actix_session::Session;
use actix_web::{get, post, put, web, web::Data, HttpResponse, Responder};
use serde::Deserialize;

use crate::actors::AppState;

use crate::actors::produto::{
    Atualizar as ProdutoAtualizar, AtualizarValor as ProdutoAtualizarValor, Criar as ProdutoCriar,
    CriarValor as ProdutoCriarValor, Listar as ProdutosListar, ListarDoTipo as ProdutoListarDoTipo,
    ListarTipos as ProdutosListarTipos, ListarValores as ProdutoListarValores,
    Pegar as ProdutoPegar, PegarValor as ProdutoPegarValor,
};

#[derive(Deserialize)]
struct InfoNovo {
    tipo_id: i32,
    unidade_medida_id: i32,
    nome: String,
    descricao: Option<String>,
}

#[derive(Deserialize)]
struct InfoAtualizar {
    id: i32,
    tipo_id: i32,
    unidade_medida_id: i32,
    nome: String,
    descricao: Option<String>,
}

#[derive(Deserialize)]
struct InfoNovoValor {
    produto_id: i32,
    cliente_fornecedor_id: Option<i32>,
    valor: bigdecimal::BigDecimal,
    data: chrono::NaiveDate,
}

#[derive(Deserialize)]
struct InfoAtualizarValor {
    id: i32,
    produto_id: i32,
    cliente_fornecedor_id: Option<i32>,
    valor: bigdecimal::BigDecimal,
    data: chrono::NaiveDate,
}

// ResType: Produto
#[post("/produto")]
async fn criar(info: web::Json<InfoNovo>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(ProdutoCriar {
            tipo_id: info.tipo_id,
            unidade_medida_id: info.unidade_medida_id,
            nome: info.nome.clone(),
            descricao: info.descricao.clone(),
        })
        .await
    {
        Ok(Ok(produto)) => HttpResponse::Ok().json(produto),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: Produto
#[get("/produto/{id}")]
async fn pegar(id: web::Path<i32>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db.send(ProdutoPegar { id: *id }).await {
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
            unidade_medida_id: info.unidade_medida_id,
            nome: info.nome.clone(),
            descricao: info.descricao.clone(),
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

// ResType: Vec<Tipo>
#[get("/produtos/tipos")]
async fn listar_tipos(state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db.send(ProdutosListarTipos {}).await {
        Ok(Ok(tipos)) => HttpResponse::Ok().json(tipos),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: Vec<Produto>
#[get("/produtos/para-plantar")]
async fn listar_para_plantar(state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(ProdutoListarDoTipo {
            tipo: "SEMENTE".to_string(),
        })
        .await
    {
        Ok(Ok(produtos)) => HttpResponse::Ok().json(produtos),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: ProdutoValor
#[post("/produto/valor")]
async fn criar_valor(
    session: Session,
    info: web::Json<InfoNovoValor>,
    state: Data<AppState>,
) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(ProdutoCriarValor {
            usuario_id: crate::api::pegar_usuario_id_sessao(&session),
            produto_id: info.produto_id,
            cliente_fornecedor_id: info.cliente_fornecedor_id,
            valor: info.valor.clone(),
            data: info.data,
        })
        .await
    {
        Ok(Ok(produto_valor)) => HttpResponse::Ok().json(produto_valor),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: ProdutoValor
#[get("/produto/valores/{valor_id}")]
async fn pegar_valor(valor_id: web::Path<i32>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(ProdutoPegarValor {
            valor_id: *valor_id,
        })
        .await
    {
        Ok(Ok(produto_valor)) => HttpResponse::Ok().json(produto_valor),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: ProdutoValor
#[put("/produto/valor")]
async fn atualizar_valor(
    session: Session,
    info: web::Json<InfoAtualizarValor>,
    state: Data<AppState>,
) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(ProdutoAtualizarValor {
            id: info.id,
            usuario_id: crate::api::pegar_usuario_id_sessao(&session),
            produto_id: info.produto_id,
            cliente_fornecedor_id: info.cliente_fornecedor_id,
            valor: info.valor.clone(),
            data: info.data,
        })
        .await
    {
        Ok(Ok(produto_valor)) => HttpResponse::Ok().json(produto_valor),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: Vec<ProdutoValor>
#[get("/produto/{id}/valores")]
async fn listar_valores(id: web::Path<i32>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db.send(ProdutoListarValores { produto_id: *id }).await {
        Ok(Ok(produto_valores)) => HttpResponse::Ok().json(produto_valores),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: Produto
#[get("/produto/melhor_eficiencia")]
async fn pegar_melhor_eficiencia(id: web::Path<i32>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db.send(ProdutoListarValores { produto_id: *id }).await {
        Ok(Ok(produto_valores)) => HttpResponse::Ok().json(produto_valores),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

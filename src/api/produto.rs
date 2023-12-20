use actix_web::{delete, get, post, put, web, web::Data, HttpResponse, Responder};
use serde::Deserialize;

use crate::actors::AppState;

use crate::actors::produto::Atualizar as ProdutoAtualizar;
use crate::actors::produto::Criar as ProdutoCriar;
use crate::actors::produto::Deletar as ProdutoDeletar;
use crate::actors::produto::Listar as ProdutosListar;
use crate::actors::produto::ListarDoTipo as ProdutoListarDoTipo;
use crate::actors::produto::ListarExcetoDoTipo as ProdutoListarExcetoDoTipo;
use crate::actors::produto::ListarFiltros;
use crate::actors::produto::ListarTipos as ProdutosListarTipos;
use crate::actors::produto::MelhorEficiencia as ProdutosMelhorEficiencia;
use crate::actors::produto::Paginacao as ProdutosPaginacao;
use crate::actors::produto::PaginacaoFiltros as ProdutosPaginacaoFiltros;
use crate::actors::produto::Pegar as ProdutoPegar;
use crate::actors::tipo::Listar as TipoListar;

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
struct InfoMelhorEficiencia {
    pratica_agricola_id: i32,
    produto_plantado_id: i32,
    produto_usar_id: i32,
}

#[derive(Deserialize)]
struct FiltroPaginacao {
    tipo_id: Option<i32>,
    nome: Option<String>,
}

#[derive(Deserialize)]
struct FiltroListar {
    id: Option<i32>,
    nome: Option<String>,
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

// ResType: ProdutoFE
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

// ResType: Produto
#[delete("/produto/{id}")]
async fn deletar(id: web::Path<i32>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    crate::api_match_action_default!(db.send(ProdutoDeletar { id: *id }).await)
}

// ResType: Vec<Produto>
#[get("/produtos")]
async fn listar(filtros: web::Query<FiltroListar>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(ProdutosListar {
            filtros: ListarFiltros {
                id: filtros.id,
                nome: filtros.nome.clone(),
            },
        })
        .await
    {
        Ok(Ok(produtos)) => HttpResponse::Ok().json(produtos),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: PaginateData<Vec<Produto>>
#[get("/produtos/paginate")]
async fn paginate(
    pagination: actix_web_pagination::Pagination,
    filtros: web::Query<FiltroPaginacao>,
    state: Data<AppState>,
) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(ProdutosPaginacao {
            filtros: ProdutosPaginacaoFiltros {
                tipo_id: filtros.tipo_id,
                nome: filtros.nome.clone(),
            },
            pagination,
        })
        .await
    {
        Ok(Ok(produtos)) => HttpResponse::Ok().json(produtos),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: Vec<TipoFE>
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
async fn listar_para_plantar(
    filtros: web::Query<FiltroListar>,
    state: Data<AppState>,
) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(ProdutoListarDoTipo {
            tipo: "SEMENTE".to_string(),
            filtros: ListarFiltros {
                id: filtros.id,
                nome: filtros.nome.clone(),
            },
        })
        .await
    {
        Ok(Ok(produtos)) => HttpResponse::Ok().json(produtos),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: Vec<Produto>
#[get("/produtos/utilizar-safra")]
async fn listar_para_utilizar_safra(
    filtros: web::Query<FiltroListar>,
    state: Data<AppState>,
) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(ProdutoListarExcetoDoTipo {
            tipo: "SEMENTE".to_string(),
            filtros: ListarFiltros {
                id: filtros.id,
                nome: filtros.nome.clone(),
            },
        })
        .await
    {
        Ok(Ok(produtos)) => HttpResponse::Ok().json(produtos),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: InfoProdutoMelhorEficienciaFE
#[post("/produto/melhor-eficiencia")]
async fn pegar_melhor_eficiencia(
    info: web::Json<InfoMelhorEficiencia>,
    state: Data<AppState>,
) -> impl Responder {
    let db = state.as_ref().db.clone();

    crate::api_match_action_default!(
        db.send(ProdutosMelhorEficiencia {
            pratica_agricola_id: info.pratica_agricola_id,
            produto_plantado_id: info.produto_plantado_id,
            produto_usar_id: info.produto_usar_id,
        })
        .await
    )
}

// ResType: Vec<Produto>
#[get("/produto/unidade-medidas")]
async fn listar_unidade_medidas(state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(TipoListar {
            tipo: "UNIDADE_MEDIDA".to_string(),
        })
        .await
    {
        Ok(Ok(tipos)) => HttpResponse::Ok().json(tipos),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

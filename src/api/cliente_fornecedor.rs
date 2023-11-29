use actix_web::{get, post, web, web::Data, HttpResponse, Responder};
use serde::Deserialize;

use crate::actors::AppState;

use crate::actors::cliente_fornecedor::Criar as ClienteCriar;
use crate::actors::cliente_fornecedor::Listar as ClienteListar;
use crate::actors::cliente_fornecedor::ListarFiltros as ClienteListarFiltros;
use crate::actors::cliente_fornecedor::Paginacao as ClientePaginacao;
use crate::actors::cliente_fornecedor::PaginacaoFiltros as ClientePaginacaoFiltros;
use crate::actors::cliente_fornecedor::Pegar as ClientePegar;

#[derive(Deserialize, Clone)]
pub struct SubInfoNovaPessoaFisica {
    pub sobrenome: String,
    pub cpf: String,
}

#[derive(Deserialize, Clone)]
pub struct SubInfoNovaPessoaJuridica {
    pub razao_social: String,
    pub cnpj: String,
}

#[derive(Deserialize)]
struct InfoNovo {
    nome: String,
    pessoa_fisica: Option<SubInfoNovaPessoaFisica>,
    pessoa_juridica: Option<SubInfoNovaPessoaJuridica>,
    inscricao_estadual: Option<String>,
    inscricao_municipal: Option<String>,
}

#[derive(Deserialize)]
struct FiltroPaginacao {
    nome: Option<String>,
    inscricao_municipal: Option<String>,
    inscricao_estadual: Option<String>,
}

#[derive(Deserialize)]
struct FiltroListar {
    id: Option<i32>,
    nome: Option<String>,
}

// ResType: ClienteFornecedorFE
#[post("/clientes")]
async fn criar(info: web::Json<InfoNovo>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(ClienteCriar {
            nome: info.nome.clone(),
            pessoa_fisica: info.pessoa_fisica.clone(),
            pessoa_juridica: info.pessoa_juridica.clone(),
            inscricao_estadual: info.inscricao_estadual.clone(),
            inscricao_municipal: info.inscricao_municipal.clone(),
        })
        .await
    {
        Ok(Ok(cliente)) => HttpResponse::Ok().json(cliente),
        err => HttpResponse::InternalServerError().json(format!("Something went wrong: {:?}", err)),
    }
}

// ResType: ClienteFornecedorFE
#[get("/cliente/{id}")]
async fn pegar(id: web::Path<i32>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db.send(ClientePegar { id: *id }).await {
        Ok(Ok(cliente)) => HttpResponse::Ok().json(cliente),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: Vec<ClienteFornecedorFE>
#[get("/clientes")]
async fn listar(filtros: web::Query<FiltroListar>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(ClienteListar {
            filtros: ClienteListarFiltros {
                id: filtros.id,
                nome: filtros.nome.clone(),
            },
        })
        .await
    {
        Ok(Ok(clientes)) => HttpResponse::Ok().json(clientes),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: PaginateData<Vec<ClienteFornecedorFE>>
#[get("/clientes/paginate")]
async fn paginate(
    pagination: actix_web_pagination::Pagination,
    filtros: web::Query<FiltroPaginacao>,
    state: Data<AppState>,
) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(ClientePaginacao {
            filtros: ClientePaginacaoFiltros {
                nome: filtros.nome.clone(),
                inscricao_estadual: filtros.inscricao_estadual.clone(),
                inscricao_municipal: filtros.inscricao_municipal.clone(),
            },
            pagination,
        })
        .await
    {
        Ok(Ok(clientes)) => HttpResponse::Ok().json(clientes),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

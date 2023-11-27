use actix_web::{get, post, put, web, web::Data, HttpResponse, Responder};
use serde::Deserialize;

use crate::actors::AppState;

use crate::actors::municipio::Atualizar as MunicipioAtualizar;
use crate::actors::municipio::Criar as MunicipioCriar;
use crate::actors::municipio::Paginacao as MunicipiosPaginacao;
use crate::actors::municipio::PaginacaoFiltros as MunicipiosPaginacaoFiltros;
use crate::actors::municipio::Pegar as MunicipioPegar;

#[derive(Deserialize)]
struct InfoCriar {
    estado_id: i32,
    nome: String,
}

#[derive(Deserialize)]
struct InfoAtualizar {
    id: i32,
    estado_id: i32,
    nome: String,
}

#[derive(Deserialize)]
struct FiltroPaginacao {
    estado_sigla: Option<String>,
    nome: Option<String>,
}

// ResType: Municipio
#[post("/municipio")]
async fn criar(info: web::Json<InfoCriar>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(MunicipioCriar {
            estado_id: info.estado_id,
            nome: info.nome.clone(),
        })
        .await
    {
        Ok(Ok(municipio)) => HttpResponse::Ok().json(municipio),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: Municipio
#[get("/municipio/{id}")]
async fn pegar(id: web::Path<i32>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db.send(MunicipioPegar { id: *id }).await {
        Ok(Ok(municipio)) => HttpResponse::Ok().json(municipio),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: Municipio
#[put("/municipio")]
async fn atualizar(info: web::Json<InfoAtualizar>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(MunicipioAtualizar {
            id: info.id,
            estado_id: info.estado_id,
            nome: info.nome.clone(),
        })
        .await
    {
        Ok(Ok(municipio)) => HttpResponse::Ok().json(municipio),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: PaginateData<Vec<MunicipioFE>>
#[get("/municipios/paginate")]
async fn paginate(
    pagination: actix_web_pagination::Pagination,
    filtros: web::Query<FiltroPaginacao>,
    state: Data<AppState>,
) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(MunicipiosPaginacao {
            filtros: MunicipiosPaginacaoFiltros {
                estado_sigla: filtros.estado_sigla.clone(),
                nome: filtros.nome.clone(),
            },
            pagination,
        })
        .await
    {
        Ok(Ok(municipios)) => HttpResponse::Ok().json(municipios),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

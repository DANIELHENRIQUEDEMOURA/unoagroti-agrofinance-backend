use actix_web::{get, post, put, web, web::Data, HttpResponse, Responder};
use serde::Deserialize;

use crate::actors::AppState;

use crate::actors::municipio::Atualizar as MunicipioAtualizar;
use crate::actors::municipio::Criar as MunicipioCriar;
use crate::actors::municipio::Listar as MunicipiosListar;
use crate::actors::municipio::ListarFiltros as MunicipiosListarFiltros;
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
struct FiltroListar {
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

// ResType: Vec<MunicipioFE>
#[get("/municipios")]
async fn listar(filtros: web::Query<FiltroListar>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(MunicipiosListar {
            filtros: MunicipiosListarFiltros {
                estado_sigla: filtros.estado_sigla.clone(),
                nome: filtros.nome.clone(),
            },
        })
        .await
    {
        Ok(Ok(municipios)) => HttpResponse::Ok().json(municipios),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

use actix_web::{get, post, web, web::Data, HttpResponse, Responder};
use serde::Deserialize;

use crate::actors::AppState;

use crate::actors::municipio::Criar as MunicipioCriar;
use crate::actors::municipio::Listar as MunicipiosListar;

#[derive(Deserialize)]
struct InfoCriar {
    estado_id: i32,
    nome: String,
    codigo_ibge: i32,
}

// ResType: Municipio
#[post("/municipio")]
async fn criar(info: web::Json<InfoCriar>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(MunicipioCriar {
            estado_id: info.estado_id,
            nome: info.nome.clone(),
            codigo_ibge: info.codigo_ibge.clone(),
        })
        .await
    {
        Ok(Ok(municipio)) => HttpResponse::Ok().json(municipio),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: Vec<Municipio>
#[get("/municipios")]
async fn listar(state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db.send(MunicipiosListar {}).await {
        Ok(Ok(municipios)) => HttpResponse::Ok().json(municipios),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

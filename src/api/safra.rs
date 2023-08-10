use actix_session::Session;
use actix_web::{get, post, web, web::Data, HttpResponse, Responder};
use serde::Deserialize;

use crate::actors::AppState;

use crate::actors::safra::Criar as SafraCriar;
use crate::actors::safra::Listar as SafrasListar;
use crate::actors::safra::Pegar as SafraPegar;

#[derive(Deserialize)]
struct SafraNova {
    fazenda_id: i32,
    produto_plantado_id: i32,
    talhao: String,
    area_ha: bigdecimal::BigDecimal,
    data_plantio: Option<chrono::NaiveDate>,
    data_colheita: Option<chrono::NaiveDate>,
}

// ResType: Safra
#[post("/safra")]
async fn criar(
    session: Session,
    info: web::Json<SafraNova>,
    state: Data<AppState>,
) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(SafraCriar {
            fazenda_id: info.fazenda_id,
            entidade_id: session.get::<i32>("entidade_id").unwrap().unwrap(),
            produto_plantado_id: info.produto_plantado_id,
            talhao: info.talhao.clone(),
            area_ha: info.area_ha.clone(),
            data_plantio: info.data_plantio,
            data_colheita: info.data_colheita,
        })
        .await
    {
        Ok(Ok(safra)) => HttpResponse::Ok().json(safra),
        Ok(Err(error)) => HttpResponse::BadRequest().json(format!("{}", error)),
        Err(_) => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: Safra
#[get("/safra/{id}")]
async fn pegar(path: web::Path<i32>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db.send(SafraPegar { id: *path }).await {
        Ok(Ok(safra)) => HttpResponse::Ok().json(safra),
        Ok(Err(error)) => HttpResponse::BadRequest().json(format!("{}", error)),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: Vec<Safra>
#[get("/safras")]
async fn listar(session: Session, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(SafrasListar {
            entidade_id: session.get::<i32>("entidade_id").unwrap().unwrap(),
        })
        .await
    {
        Ok(Ok(safras)) => HttpResponse::Ok().json(safras),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

use actix_web::{get, web, web::Data, HttpResponse, Responder};
use serde::Deserialize;

use crate::actors::AppState;

use crate::actors::pessoa::Listar as PessoaListar;
use crate::actors::pessoa::ListarFiltros as PessoaListarFiltros;

#[derive(Deserialize)]
struct FiltroListar {
    id: Option<i32>,
    nome: Option<String>,
}

// ResType: Vec<PessoaFE>
#[get("/pessoas")]
async fn listar(filtros: web::Query<FiltroListar>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(PessoaListar {
            filtros: PessoaListarFiltros {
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

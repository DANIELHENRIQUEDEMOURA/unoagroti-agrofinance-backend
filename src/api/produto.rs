use actix_web::{get, web::Data, HttpResponse, Responder};

use crate::actors::AppState;

use crate::actors::produto::Listar as ProdutosListar;

// ResType: Vec<Produto>
#[get("/produtos")]
async fn listar(state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db.send(ProdutosListar {}).await {
        Ok(Ok(produtos)) => HttpResponse::Ok().json(produtos),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

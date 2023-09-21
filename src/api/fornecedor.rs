use actix_web::{get, web::Data, HttpResponse, Responder};

use crate::actors::AppState;

use crate::actors::fornecedor::Listar as FornecedorListar;

// ResType: Vec<FornecedorFE>
#[get("/fornecedores")]
async fn listar(state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db.send(FornecedorListar {}).await {
        Ok(Ok(fornecedores)) => HttpResponse::Ok().json(fornecedores),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

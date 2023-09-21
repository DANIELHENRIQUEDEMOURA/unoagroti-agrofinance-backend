use crate::models::fornecedor::FornecedorFE;
use actix::{Handler, Message};
use diesel::prelude::*;

use super::db::DbActor;

#[derive(Message)]
#[rtype(result = "QueryResult<Vec<FornecedorFE>>")]
pub struct Listar {}

impl Handler<Listar> for DbActor {
    type Result = QueryResult<Vec<FornecedorFE>>;

    fn handle(&mut self, _: Listar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::fornecedor::listar_fe(&mut conn)
    }
}

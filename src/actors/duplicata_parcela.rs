use crate::models::duplicata_parcela::DuplicataParcela;
use actix::{Handler, Message};
use diesel::prelude::*;

use super::db::DbActor;

#[derive(Message)]
#[rtype(result = "QueryResult<Vec<DuplicataParcela>>")]
pub struct Listar {
    pub entidade_id: i32,
}

impl Handler<Listar> for DbActor {
    type Result = QueryResult<Vec<DuplicataParcela>>;

    fn handle(&mut self, info: Listar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::duplicata_parcela::listar_da_entidade(&mut conn, info.entidade_id)
    }
}

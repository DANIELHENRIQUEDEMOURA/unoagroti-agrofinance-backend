use crate::models::duplicata_parcela::{DuplicataParcela, DuplicataParcelaFE};
use actix::{Handler, Message};
use diesel::prelude::*;

use super::db::DbActor;

#[derive(Message)]
#[rtype(result = "QueryResult<DuplicataParcela>")]
pub struct Pegar {
    pub id: i32,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Vec<DuplicataParcelaFE>>")]
pub struct Listar {
    pub entidade_id: i32,
}

impl Handler<Pegar> for DbActor {
    type Result = QueryResult<DuplicataParcela>;

    fn handle(&mut self, info: Pegar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::duplicata_parcela::pegar(&mut conn, info.id)
    }
}

impl Handler<Listar> for DbActor {
    type Result = QueryResult<Vec<DuplicataParcelaFE>>;

    fn handle(&mut self, info: Listar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::duplicata_parcela::listar_fe_da_entidade(&mut conn, info.entidade_id)
    }
}

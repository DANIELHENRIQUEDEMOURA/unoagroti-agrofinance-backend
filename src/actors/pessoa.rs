use crate::models::pessoa::Pessoa;
use actix::{Handler, Message};
use diesel::prelude::*;

use super::db::DbActor;

#[derive(Message)]
#[rtype(result = "QueryResult<Vec<Pessoa>>")]
pub struct Listar {}

impl Handler<Listar> for DbActor {
    type Result = QueryResult<Vec<Pessoa>>;

    fn handle(&mut self, info: Listar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::pessoa::listar(&mut conn)
    }
}

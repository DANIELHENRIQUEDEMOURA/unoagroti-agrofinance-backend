use crate::models::pessoa::PessoaFE;
use actix::{Handler, Message};
use diesel::prelude::*;

use super::db::DbActor;

#[derive(Message)]
#[rtype(result = "QueryResult<Vec<PessoaFE>>")]
pub struct Listar {
    pub filtros: ListarFiltros,
}

pub struct ListarFiltros {
    pub id: Option<i32>,
    pub nome: Option<String>,
}

impl Handler<Listar> for DbActor {
    type Result = QueryResult<Vec<PessoaFE>>;

    fn handle(&mut self, info: Listar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::pessoa::listar_com_filtro(&mut conn, info.filtros.id, info.filtros.nome)
    }
}

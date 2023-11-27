use crate::{models::municipio::{Municipio, MunicipioFE, NovoMunicipio}, types::PaginateResult};
use actix::{Handler, Message};
use diesel::prelude::*;

use super::db::DbActor;

#[derive(Message)]
#[rtype(result = "QueryResult<Municipio>")]
pub struct Criar {
    pub estado_id: i32,
    pub nome: String,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Municipio>")]
pub struct Pegar {
    pub id: i32,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Municipio>")]
pub struct Atualizar {
    pub id: i32,
    pub estado_id: i32,
    pub nome: String,
}

#[derive(Message)]
#[rtype(result = "PaginateResult<Vec<MunicipioFE>>")]
pub struct Paginacao {
    pub filtros: PaginacaoFiltros,
    pub pagination: actix_web_pagination::Pagination,
}

pub struct PaginacaoFiltros {
    pub estado_sigla: Option<String>,
    pub nome: Option<String>,
}

impl Handler<Criar> for DbActor {
    type Result = QueryResult<Municipio>;

    fn handle(&mut self, info: Criar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::municipio::criar(
            &mut conn,
            NovoMunicipio {
                estado_id: info.estado_id,
                nome: info.nome,
            },
        )
    }
}

impl Handler<Pegar> for DbActor {
    type Result = QueryResult<Municipio>;

    fn handle(&mut self, info: Pegar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::municipio::pegar(&mut conn, info.id)
    }
}

impl Handler<Atualizar> for DbActor {
    type Result = QueryResult<Municipio>;

    fn handle(&mut self, info: Atualizar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::municipio::atualizar(
            &mut conn,
            Municipio {
                id: info.id,
                estado_id: info.estado_id,
                nome: info.nome,
            },
        )
    }
}

impl Handler<Paginacao> for DbActor {
    type Result = PaginateResult<Vec<MunicipioFE>>;

    fn handle(&mut self, info: Paginacao, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");

        crate::services::municipio::listar_fe(
            &mut conn,
            info.pagination,
            info.filtros.estado_sigla,
            info.filtros.nome,
        )
    }
}

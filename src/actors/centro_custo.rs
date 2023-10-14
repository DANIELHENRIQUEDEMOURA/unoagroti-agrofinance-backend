use crate::{
    models::centro_custo::{CentroCusto, NovoCentroCusto},
    types::AgroResult,
};
use actix::{Handler, Message};
use diesel::prelude::*;

use super::db::DbActor;

#[derive(Message)]
#[rtype(result = "QueryResult<CentroCusto>")]
pub struct Criar {
    pub entidade_id: i32,
    pub centro_custo_id: Option<i32>,
    pub nome: String,
    pub descricao: Option<String>,
}

#[derive(Message)]
#[rtype(result = "QueryResult<CentroCusto>")]
pub struct Pegar {
    pub id: i32,
}

#[derive(Message)]
#[rtype(result = "QueryResult<CentroCusto>")]
pub struct Atualizar {
    pub id: i32,
    pub entidade_id: i32,
    pub centro_custo_id: Option<i32>,
    pub nome: String,
    pub descricao: Option<String>,
}

#[derive(Message)]
#[rtype(result = "AgroResult<CentroCusto>")]
pub struct Deletar {
    pub id: i32,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Vec<CentroCusto>>")]
pub struct Listar {
    pub entidade_id: i32,
}

impl Handler<Criar> for DbActor {
    type Result = QueryResult<CentroCusto>;

    fn handle(&mut self, info: Criar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::centro_custo::criar(
            &mut conn,
            NovoCentroCusto {
                entidade_id: info.entidade_id,
                centro_custo_id: info.centro_custo_id,
                nome: info.nome.clone(),
                descricao: info.descricao.clone(),
            },
        )
    }
}

impl Handler<Pegar> for DbActor {
    type Result = QueryResult<CentroCusto>;

    fn handle(&mut self, info: Pegar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::centro_custo::pegar(&mut conn, info.id)
    }
}

impl Handler<Atualizar> for DbActor {
    type Result = QueryResult<CentroCusto>;

    fn handle(&mut self, info: Atualizar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::centro_custo::atualizar(
            &mut conn,
            CentroCusto {
                id: info.id,
                entidade_id: info.entidade_id,
                centro_custo_id: info.centro_custo_id,
                nome: info.nome.clone(),
                descricao: info.descricao.clone(),
            },
        )
    }
}

impl Handler<Deletar> for DbActor {
    type Result = AgroResult<CentroCusto>;

    fn handle(&mut self, info: Deletar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::centro_custo::deletar(&mut conn, info.id)
    }
}

impl Handler<Listar> for DbActor {
    type Result = QueryResult<Vec<CentroCusto>>;

    fn handle(&mut self, info: Listar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::centro_custo::listar_da_entidade(&mut conn, info.entidade_id)
    }
}

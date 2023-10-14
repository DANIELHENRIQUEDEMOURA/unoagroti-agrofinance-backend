use crate::models::municipio::{Municipio, NovoMunicipio};
use actix::{Handler, Message};
use diesel::prelude::*;

use super::db::DbActor;

#[derive(Message)]
#[rtype(result = "QueryResult<Municipio>")]
pub struct Criar {
    pub estado_id: i32,
    pub nome: String,
    pub codigo_ibge: i32,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Municipio>")]
pub struct Atualizar {
    pub id: i32,
    pub estado_id: i32,
    pub nome: String,
    pub codigo_ibge: i32,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Vec<Municipio>>")]
pub struct Listar {}

impl Handler<Criar> for DbActor {
    type Result = QueryResult<Municipio>;

    fn handle(&mut self, info: Criar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::municipio::criar(
            &mut conn,
            NovoMunicipio {
                estado_id: info.estado_id,
                nome: info.nome,
                codigo_ibge: info.codigo_ibge,
            },
        )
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
                codigo_ibge: info.codigo_ibge,
            },
        )
    }
}

impl Handler<Listar> for DbActor {
    type Result = QueryResult<Vec<Municipio>>;

    fn handle(&mut self, _: Listar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::municipio::listar(&mut conn)
    }
}

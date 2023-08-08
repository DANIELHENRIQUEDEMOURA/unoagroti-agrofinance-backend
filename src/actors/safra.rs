use crate::models::safra::NovaSafra;
use crate::models::{centro_custo::NovoCentroCusto, safra::Safra};

use actix::{Handler, Message};
use diesel::prelude::*;

use super::db::DbActor;

#[derive(Message)]
#[rtype(result = "QueryResult<Safra>")]
pub struct Criar {
    pub fazenda_id: i32,
    pub entidade_id: i32,
    pub produto_plantado_id: i32,
    pub talhao: String,
    pub area_ha: bigdecimal::BigDecimal,
    pub data_plantio: Option<chrono::NaiveDate>,
    pub data_colheita: Option<chrono::NaiveDate>,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Safra>")]
pub struct Pegar {
    pub id: i32,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Safra>")]
pub struct Atualizar {
    pub id: i32,
    pub fazenda_id: i32,
    pub entidade_id: i32,
    pub centro_custo_id: i32,
    pub produto_plantado_id: i32,
    pub talhao: String,
    pub area_ha: bigdecimal::BigDecimal,
    pub data_plantio: Option<chrono::NaiveDate>,
    pub data_colheita: Option<chrono::NaiveDate>,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Vec<Safra>>")]
pub struct Listar {
    pub entidade_id: i32,
}

impl Handler<Criar> for DbActor {
    type Result = QueryResult<Safra>;

    fn handle(&mut self, info: Criar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");

        conn.transaction(|mut t| {
            let centro_custo = crate::services::centro_custo::criar(
                &mut t,
                NovoCentroCusto {
                    entidade_id: info.entidade_id,
                    nome: "Safra".to_string(),
                    centro_custo_id: None,
                    descricao: None,
                },
            );

            match centro_custo {
                Ok(centro_custo) => crate::services::safra::criar(
                    &mut t,
                    NovaSafra {
                        entidade_id: info.entidade_id,
                        fazenda_id: info.fazenda_id,
                        centro_custo_id: centro_custo.id,
                        produto_plantado_id: info.produto_plantado_id,
                        talhao: info.talhao,
                        area_ha: info.area_ha,
                        data_plantio: info.data_plantio,
                        data_colheita: info.data_colheita,
                    },
                ),
                Err(err) => Err(err),
            }
        })
    }
}

impl Handler<Pegar> for DbActor {
    type Result = QueryResult<Safra>;

    fn handle(&mut self, info: Pegar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::safra::pegar(&mut conn, info.id)
    }
}

impl Handler<Atualizar> for DbActor {
    type Result = QueryResult<Safra>;

    fn handle(&mut self, info: Atualizar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::safra::atualizar(
            &mut conn,
            Safra {
                id: info.id,
                entidade_id: info.entidade_id,
                fazenda_id: info.fazenda_id,
                centro_custo_id: info.centro_custo_id,
                produto_plantado_id: info.produto_plantado_id,
                talhao: info.talhao,
                area_ha: info.area_ha,
                data_plantio: info.data_plantio,
                data_colheita: info.data_colheita,
            },
        )
    }
}

impl Handler<Listar> for DbActor {
    type Result = QueryResult<Vec<Safra>>;

    fn handle(&mut self, info: Listar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::safra::listar(&mut conn, info.entidade_id)
    }
}

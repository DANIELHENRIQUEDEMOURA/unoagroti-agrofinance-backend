use crate::models::safra::{NovaSafra, SafraFE};
use crate::models::{centro_custo::NovoCentroCusto, safra::Safra};
use crate::types::PaginateResult;

use actix::{Handler, Message};
use diesel::prelude::*;

use super::db::DbActor;

#[derive(Message)]
#[rtype(result = "QueryResult<Safra>")]
pub struct Criar {
    pub fazenda_id: i32,
    pub periodo_agricola_id: i32,
    pub sistema_manejo_id: i32,
    pub entidade_id: i32,
    pub produto_plantado_id: i32,
    pub talhao: String,
    pub area_ha: bigdecimal::BigDecimal,
    pub data_plantio: Option<chrono::NaiveDate>,
    pub data_colheita: Option<chrono::NaiveDate>,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Safra>")]
pub struct Atualizar {
    pub id: i32,
    pub fazenda_id: i32,
    pub periodo_agricola_id: i32,
    pub sistema_manejo_id: i32,
    pub entidade_id: i32,
    pub produto_plantado_id: i32,
    pub talhao: String,
    pub area_ha: bigdecimal::BigDecimal,
    pub data_plantio: Option<chrono::NaiveDate>,
    pub data_colheita: Option<chrono::NaiveDate>,
}

#[derive(Message)]
#[rtype(result = "QueryResult<SafraFE>")]
pub struct Pegar {
    pub id: i32,
}

#[derive(Message)]
#[rtype(result = "PaginateResult<Vec<Safra>>")]
pub struct Paginacao {
    pub entidade_id: i32,
    pub pagination: actix_web_pagination::Pagination,
    pub filtros: PaginacaoFiltros,
}

pub struct PaginacaoFiltros {
    pub talhao: Option<String>,
    pub data_plantio: Option<chrono::NaiveDate>,
    pub data_colheita: Option<chrono::NaiveDate>,
    pub peso_colhido: Option<bigdecimal::BigDecimal>,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Safra>")]
pub struct AtualizarPesoColhido {
    pub safra_id: i32,
    pub data_colheita: chrono::NaiveDate,
    pub peso_colhido: bigdecimal::BigDecimal,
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
                    nome: format!("Safra - Talho#{}", info.talhao),
                    centro_custo_id: None,
                    descricao: None,
                },
            );
            let centro_custo = crate::match_ok_return_err!(centro_custo);

            crate::services::safra::criar(
                &mut t,
                NovaSafra {
                    entidade_id: info.entidade_id,
                    periodo_agricola_id: info.periodo_agricola_id,
                    fazenda_id: info.fazenda_id,
                    sistema_manejo_id: info.sistema_manejo_id,
                    centro_custo_id: centro_custo.id,
                    produto_plantado_id: info.produto_plantado_id,
                    talhao: info.talhao,
                    area_ha: info.area_ha,
                    data_plantio: info.data_plantio,
                    data_colheita: info.data_colheita,
                },
            )
        })
    }
}

impl Handler<Atualizar> for DbActor {
    type Result = QueryResult<Safra>;

    fn handle(&mut self, info: Atualizar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");

        conn.transaction(|mut t| {
            let safra = crate::services::safra::pegar(&mut t, info.id);
            let mut safra = crate::match_ok_return_err!(safra);

            let mut centro_custo = crate::match_ok_return_err!(
                crate::services::centro_custo::pegar(&mut t, safra.centro_custo_id)
            );

            centro_custo.nome = format!("Safra - Talho#{}", info.talhao);

            let _ = crate::match_ok_return_err!(crate::services::centro_custo::atualizar(
                &mut t,
                centro_custo
            ));

            safra.entidade_id = info.entidade_id;
            safra.periodo_agricola_id = info.periodo_agricola_id;
            safra.fazenda_id = info.fazenda_id;
            safra.sistema_manejo_id = info.sistema_manejo_id;
            safra.produto_plantado_id = info.produto_plantado_id;
            safra.talhao = info.talhao;
            safra.area_ha = info.area_ha;
            safra.data_plantio = info.data_plantio;
            safra.data_colheita = info.data_colheita;

            crate::services::safra::atualizar(&mut t, safra)
        })
    }
}

impl Handler<Pegar> for DbActor {
    type Result = QueryResult<SafraFE>;

    fn handle(&mut self, info: Pegar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::safra::pegar_fe(&mut conn, info.id)
    }
}

impl Handler<Paginacao> for DbActor {
    type Result = PaginateResult<Vec<Safra>>;

    fn handle(&mut self, info: Paginacao, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");

        crate::services::safra::listar_da_entidade(
            &mut conn,
            info.entidade_id,
            info.pagination,
            info.filtros.talhao,
            info.filtros.data_plantio,
            info.filtros.data_colheita,
            info.filtros.peso_colhido,
        )
    }
}

impl Handler<AtualizarPesoColhido> for DbActor {
    type Result = QueryResult<Safra>;

    fn handle(&mut self, info: AtualizarPesoColhido, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");

        let mut safra =
            crate::match_ok_return_err!(crate::services::safra::pegar(&mut conn, info.safra_id));

        safra.data_colheita = Some(info.data_colheita);
        safra.peso_colhido = Some(info.peso_colhido);

        crate::services::safra::atualizar(&mut conn, safra)
    }
}

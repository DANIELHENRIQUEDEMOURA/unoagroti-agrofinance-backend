use crate::models::safra::{NovaSafra, SafraFE};
use crate::models::{centro_custo::NovoCentroCusto, safra::Safra};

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
#[rtype(result = "QueryResult<Vec<Safra>>")]
pub struct Listar {
    pub entidade_id: i32,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Safra>")]
pub struct AtualizarPesoColhido {
    pub safra_id: i32,
    pub peso: i32,
    pub unidade_medida: String,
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

impl Handler<Listar> for DbActor {
    type Result = QueryResult<Vec<Safra>>;

    fn handle(&mut self, info: Listar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::safra::listar_da_entidade(&mut conn, info.entidade_id)
    }
}

impl Handler<AtualizarPesoColhido> for DbActor {
    type Result = QueryResult<Safra>;

    fn handle(&mut self, info: AtualizarPesoColhido, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");

        let safra = crate::services::safra::pegar(&mut conn, info.safra_id);
        let mut safra = crate::match_ok_return_err!(safra);

        let unidade_medida = crate::services::unidade_medida::buscar(&info.unidade_medida);
        let unidade_medida = match unidade_medida {
            Ok(unidade_medida) => unidade_medida,
            Err(_) => todo!(),
        };

        let peso_colhido = crate::services::unidade_medida::converter_para_menor_possivel(
            info.peso,
            unidade_medida,
        );

        safra.peso_colhido = Some(peso_colhido);

        crate::services::safra::atualizar(&mut conn, safra)
    }
}

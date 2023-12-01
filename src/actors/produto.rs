use crate::{
    models::{
        produto::{InfoProdutoMelhorEficienciaFE, NovoProduto, Produto, ProdutoFE},
        tipo::TipoFE,
    },
    types::{AgroResult, PaginateResult},
};
use actix::{Handler, Message};
use diesel::prelude::*;

use super::db::DbActor;

#[derive(Message)]
#[rtype(result = "QueryResult<Produto>")]
pub struct Criar {
    pub tipo_id: i32,
    pub unidade_medida_id: i32,
    pub nome: String,
    pub descricao: Option<String>,
}

#[derive(Message)]
#[rtype(result = "QueryResult<ProdutoFE>")]
pub struct Pegar {
    pub id: i32,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Produto>")]
pub struct Atualizar {
    pub id: i32,
    pub tipo_id: i32,
    pub unidade_medida_id: i32,
    pub nome: String,
    pub descricao: Option<String>,
}

#[derive(Message)]
#[rtype(result = "AgroResult<Produto>")]
pub struct Deletar {
    pub id: i32,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Vec<Produto>>")]
pub struct Listar {
    pub filtros: ListarFiltros,
}

#[derive(Message)]
#[rtype(result = "PaginateResult<Vec<Produto>>")]
pub struct Paginacao {
    pub filtros: PaginacaoFiltros,
    pub pagination: actix_web_pagination::Pagination,
}

pub struct PaginacaoFiltros {
    pub tipo_id: Option<i32>,
    pub nome: Option<String>,
}

pub struct ListarFiltros {
    pub id: Option<i32>,
    pub nome: Option<String>,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Vec<Produto>>")]
pub struct ListarDoTipo {
    pub tipo: String,
    pub filtros: ListarFiltros,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Vec<Produto>>")]
pub struct ListarExcetoDoTipo {
    pub tipo: String,
    pub filtros: ListarFiltros,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Vec<TipoFE>>")]
pub struct ListarTipos {}

#[derive(Message)]
#[rtype(result = "QueryResult<Vec<TipoFE>>")]
pub struct ListarUnidadesMedida {}

#[derive(Message)]
#[rtype(result = "AgroResult<InfoProdutoMelhorEficienciaFE>")]
pub struct MelhorEficiencia {
    pub pratica_agricola_id: i32,
    pub produto_plantado_id: i32,
    pub produto_usar_id: i32,
}

impl Handler<Criar> for DbActor {
    type Result = QueryResult<Produto>;

    fn handle(&mut self, info: Criar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::produto::criar(
            &mut conn,
            NovoProduto {
                tipo_id: info.tipo_id,
                unidade_medida_id: info.unidade_medida_id,
                nome: info.nome,
                descricao: info.descricao,
            },
        )
    }
}

impl Handler<Pegar> for DbActor {
    type Result = QueryResult<ProdutoFE>;

    fn handle(&mut self, info: Pegar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::produto::pegar(&mut conn, info.id)
    }
}

impl Handler<Atualizar> for DbActor {
    type Result = QueryResult<Produto>;

    fn handle(&mut self, info: Atualizar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::produto::atualizar(
            &mut conn,
            Produto {
                id: info.id,
                tipo_id: info.tipo_id,
                unidade_medida_id: info.unidade_medida_id,
                nome: info.nome,
                descricao: info.descricao,
            },
        )
    }
}

impl Handler<Deletar> for DbActor {
    type Result = AgroResult<Produto>;

    fn handle(&mut self, info: Deletar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::produto::deletar(&mut conn, info.id)
    }
}

impl Handler<Paginacao> for DbActor {
    type Result = PaginateResult<Vec<Produto>>;

    fn handle(&mut self, info: Paginacao, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::produto::paginate(
            &mut conn,
            info.pagination,
            info.filtros.tipo_id,
            info.filtros.nome,
        )
    }
}

impl Handler<Listar> for DbActor {
    type Result = QueryResult<Vec<Produto>>;

    fn handle(&mut self, info: Listar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::produto::listar_com_filtros(&mut conn, info.filtros.id, info.filtros.nome)
    }
}

impl Handler<ListarDoTipo> for DbActor {
    type Result = QueryResult<Vec<Produto>>;

    fn handle(&mut self, info: ListarDoTipo, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        let tipo = crate::services::tipo::pegar_pelo_tipo_chave(
            &mut conn,
            "PRODUTO_TIPO".to_string(),
            info.tipo.clone(),
        );
        let tipo = crate::match_ok_return_err!(tipo);

        crate::services::produto::listar_do_tipo_com_filtros(
            &mut conn,
            tipo.id,
            info.filtros.id,
            info.filtros.nome,
        )
    }
}

impl Handler<ListarExcetoDoTipo> for DbActor {
    type Result = QueryResult<Vec<Produto>>;

    fn handle(&mut self, info: ListarExcetoDoTipo, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        let tipo = crate::services::tipo::pegar_pelo_tipo_chave(
            &mut conn,
            "PRODUTO_TIPO".to_string(),
            info.tipo.clone(),
        );
        let tipo = crate::match_ok_return_err!(tipo);

        crate::services::produto::listar_exceto_do_tipo_com_filtro(
            &mut conn,
            tipo.id,
            info.filtros.id,
            info.filtros.nome,
        )
    }
}

impl Handler<ListarTipos> for DbActor {
    type Result = QueryResult<Vec<TipoFE>>;

    fn handle(&mut self, _: ListarTipos, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::tipo::listar(&mut conn, "PRODUTO_TIPO".to_string())
    }
}

impl Handler<ListarUnidadesMedida> for DbActor {
    type Result = QueryResult<Vec<TipoFE>>;

    fn handle(&mut self, _: ListarUnidadesMedida, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::tipo::listar(&mut conn, "UNIDADE_MEDIDA".to_string())
    }
}

impl Handler<MelhorEficiencia> for DbActor {
    type Result = AgroResult<InfoProdutoMelhorEficienciaFE>;

    fn handle(&mut self, info: MelhorEficiencia, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::produto::melhor_eficiencia(
            &mut conn,
            info.pratica_agricola_id,
            info.produto_plantado_id,
            info.produto_usar_id,
        )
    }
}

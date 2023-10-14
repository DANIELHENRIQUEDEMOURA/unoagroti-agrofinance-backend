use crate::models::{
    produto::{NovoProduto, Produto},
    produto_valor::{NovoProdutoValor, ProdutoValor},
    tipo::Tipo,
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
#[rtype(result = "QueryResult<Produto>")]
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
#[rtype(result = "QueryResult<Vec<Produto>>")]
pub struct Listar {}

#[derive(Message)]
#[rtype(result = "QueryResult<Vec<Produto>>")]
pub struct ListarDoTipo {
    pub tipo: String,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Vec<Tipo>>")]
pub struct ListarTipos {}

#[derive(Message)]
#[rtype(result = "QueryResult<Vec<Tipo>>")]
pub struct ListarUnidadesMedida {}

#[derive(Message)]
#[rtype(result = "QueryResult<ProdutoValor>")]
pub struct CriarValor {
    pub usuario_id: i32,
    pub produto_id: i32,
    pub cliente_fornecedor_id: Option<i32>,
    pub valor: bigdecimal::BigDecimal,
    pub data: chrono::NaiveDate,
}

#[derive(Message)]
#[rtype(result = "QueryResult<ProdutoValor>")]
pub struct PegarValor {
    pub valor_id: i32,
}

#[derive(Message)]
#[rtype(result = "QueryResult<ProdutoValor>")]
pub struct AtualizarValor {
    pub id: i32,
    pub usuario_id: i32,
    pub produto_id: i32,
    pub cliente_fornecedor_id: Option<i32>,
    pub valor: bigdecimal::BigDecimal,
    pub data: chrono::NaiveDate,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Vec<ProdutoValor>>")]
pub struct ListarValores {
    pub produto_id: i32,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Produto>")]
pub struct MelhorEficiencia {
    pub produto_plantando_id: i32,
    pub produto_usar_id: i32,
    pub pratica_agricola_id: i32,
}

/*
select
    s.id as safra_id,
    s.peso_colhido,
    sum(ep.quantidade) / s.area_he as quantidade_por_ha
from
    safras s
    join safra_uso_produtos sup on sup.safra_id = s.id
    join estoque_produtos ep on ep.id = sup.lancamento_baixa_estoque_id
where
    sup.pratica_agricola_id = 1
    and ep.produto_id = 1
group by
    1, 2


select
    sum(ep.quantidade) / s.area_he as quantidade_por_ha
from
    safras s
    join safra_uso_produtos sup on sup.safra_id = s.id
    join estoque_produtos ep on ep.id = sup.lancamento_baixa_estoque_id
group by
    s.id,
    s.peso_colhido,
    sup.pratica_agricola_id,
    ep.produto_id
*/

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
    type Result = QueryResult<Produto>;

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

impl Handler<Listar> for DbActor {
    type Result = QueryResult<Vec<Produto>>;

    fn handle(&mut self, _: Listar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::produto::listar(&mut conn)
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

        crate::services::produto::listar_do_tipo(&mut conn, tipo.id)
    }
}

impl Handler<ListarTipos> for DbActor {
    type Result = QueryResult<Vec<Tipo>>;

    fn handle(&mut self, _: ListarTipos, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::tipo::listar(&mut conn, "PRODUTO_TIPO".to_string())
    }
}

impl Handler<ListarUnidadesMedida> for DbActor {
    type Result = QueryResult<Vec<Tipo>>;

    fn handle(&mut self, _: ListarUnidadesMedida, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::tipo::listar(&mut conn, "UNIDADE_MEDIDA".to_string())
    }
}

impl Handler<CriarValor> for DbActor {
    type Result = QueryResult<ProdutoValor>;

    fn handle(&mut self, info: CriarValor, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::produto_valor::criar(
            &mut conn,
            NovoProdutoValor {
                usuario_id: info.usuario_id,
                produto_id: info.produto_id,
                cliente_fornecedor_id: info.cliente_fornecedor_id,
                valor: info.valor,
                data: info.data,
            },
        )
    }
}

impl Handler<PegarValor> for DbActor {
    type Result = QueryResult<ProdutoValor>;

    fn handle(&mut self, info: PegarValor, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::produto_valor::pegar(&mut conn, info.valor_id)
    }
}

impl Handler<AtualizarValor> for DbActor {
    type Result = QueryResult<ProdutoValor>;

    fn handle(&mut self, info: AtualizarValor, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::produto_valor::atualizar(
            &mut conn,
            ProdutoValor {
                id: info.id,
                usuario_id: info.usuario_id,
                produto_id: info.produto_id,
                cliente_fornecedor_id: info.cliente_fornecedor_id,
                valor: info.valor,
                data: info.data,
            },
        )
    }
}

impl Handler<ListarValores> for DbActor {
    type Result = QueryResult<Vec<ProdutoValor>>;

    fn handle(&mut self, info: ListarValores, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::produto_valor::listar(&mut conn, info.produto_id)
    }
}

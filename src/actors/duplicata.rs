use crate::{
    match_ok_return_err,
    models::{
        duplicata::{Duplicata, NovaDuplicata},
        duplicata_detalhe::NovoDuplicataDetalhe,
        duplicata_parcela::NovaDuplicataParcela,
        duplicata_parcela_hist::NovaDuplicataParcelaHist,
        estoque_produto::NovoEstoqueProduto,
        produto_valor::NovoProdutoValor,
    },
};
use actix::{Handler, Message};
use bigdecimal::{BigDecimal, Zero};
use diesel::prelude::*;

use super::db::DbActor;

#[derive(Message)]
#[rtype(result = "QueryResult<Duplicata>")]
pub struct CriarComNParcelas {
    pub centro_custo_id: i32,
    pub entidade_id: i32,
    pub conta_id: i32,
    pub pessoa_id: i32,
    pub usuario_id: i32,
    pub quantidade_parcelas: i16,
    pub valor_cobrado: bigdecimal::BigDecimal,
    pub sinal: i16,
    pub data_lancamento: chrono::NaiveDate,
    pub data_vencimento_primeira_parcela: chrono::NaiveDate,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Duplicata>")]
pub struct CriarComNParcelasEMovimentacaoEstoque {
    pub centro_custo_id: i32,
    pub entidade_id: i32,
    pub conta_id: i32,
    pub cliente_fornecedor_id: i32,
    pub usuario_id: i32,
    pub quantidade_parcelas: i16,
    pub sinal: i16,
    pub data_lancamento: chrono::NaiveDate,
    pub data_vencimento_primeira_parcela: chrono::NaiveDate,
    pub produtos: Vec<crate::api::contas_pagar::SubInfoProdutoComprado>,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Duplicata>")]
pub struct Pegar {
    pub id: i32,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Vec<Duplicata>>")]
pub struct Listar {
    pub entidade_id: i32,
}

struct InfoCriar {
    centro_custo_id: i32,
    entidade_id: i32,
    conta_id: i32,
    pessoa_id: i32,
    cliente_fornecedor_id: Option<i32>,
    usuario_id: i32,
    quantidade_parcelas: i16,
    valor_cobrado: bigdecimal::BigDecimal,
    sinal: i16,
    data_lancamento: chrono::NaiveDate,
    data_vencimento_primeira_parcela: chrono::NaiveDate,
    produtos: Option<Vec<crate::api::contas_pagar::SubInfoProdutoComprado>>,
}

fn salvar_duplicata_e_parcelas(
    conn: &mut diesel::r2d2::PooledConnection<diesel::r2d2::ConnectionManager<PgConnection>>,
    info: InfoCriar,
) -> QueryResult<Duplicata> {
    let moeda = crate::services::moeda::pegar_pela_sigla(conn, "R$".to_string());
    let moeda = match moeda {
        Ok(moeda) => moeda,
        Err(err) => return Err(err),
    };

    let duplicata = crate::services::duplicata::criar(
        conn,
        NovaDuplicata {
            centro_custo_id: info.centro_custo_id,
            entidade_id: info.entidade_id,
            conta_id: info.conta_id,
            moeda_id: moeda.id,
            pessoa_id: info.pessoa_id,
            usuario_id: info.usuario_id,
            numero_parcelas: info.quantidade_parcelas,
            numero_parcelas_abertas: info.quantidade_parcelas,
            valor_cobrado: info.valor_cobrado.clone(),
            valor_pago: BigDecimal::zero(),
            valor_multa: BigDecimal::zero(),
            valor_juros: BigDecimal::zero(),
            valor_desconto: BigDecimal::zero(),
            valor_aberto: info.valor_cobrado.clone(),
            status: "A".to_string(),
            sinal: info.sinal,
            data_lancamento: info.data_lancamento,
            data_ultimo_pagamento: None,
        },
    );
    let duplicata = match duplicata {
        Ok(duplicata) => duplicata,
        Err(err) => return Err(err),
    };

    // Para cada produto gerar uma movimentação no estoque e um detalha de duplicata
    match info.produtos {
        Some(produtos) => {
            for info_produto in produtos {
                let duplicata_detalhe = crate::services::duplicata_detalhe::criar(
                    conn,
                    NovoDuplicataDetalhe {
                        duplicata_id: duplicata.id,
                        produto_id: info_produto.produto_id,
                    },
                );
                let duplicata_detalhe = match duplicata_detalhe {
                    Ok(duplicata_detalhe) => duplicata_detalhe,
                    Err(err) => return Err(err),
                };

                let _ = crate::match_ok_return_err!(crate::services::estoque_produto::criar(
                    conn,
                    NovoEstoqueProduto {
                        duplicata_detalhe_id: Some(duplicata_detalhe.id),
                        estoque_id: info_produto.estoque_id,
                        produto_id: info_produto.produto_id,
                        quantidade: info_produto.quantidade.clone(),
                        data: info.data_lancamento,
                        // Contas a pagar (-1) o estoque aumenta (+1)
                        // Contas a receber (+1) o estoque diminiu (-1)
                        sinal: info.sinal * -1,
                        lancamento_manual: false,
                    },
                ));

                // Se for uma contas a pagar, vamos marcar o valor no produto
                if info.sinal == -1 {
                    // A informação 'valor_cobrado' é o valor TOTAL e não por (L, KG)
                    // Então vamos fazer uma regra de 3

                    // info_produto.quantidade valor_cobrado  =  info_produto.valor_cobrado
                    // 1                                      = X

                    let valor_produto = (info_produto.valor_cobrado / info_produto.quantidade).round(2);

                    let _ = crate::match_ok_return_err!(crate::services::produto_valor::criar(
                        conn,
                        NovoProdutoValor {
                            usuario_id: info.usuario_id,
                            produto_id: info_produto.produto_id,
                            cliente_fornecedor_id: info.cliente_fornecedor_id,
                            valor: valor_produto,
                            data: info.data_lancamento
                        }
                    ));
                }
            }
        }
        None => {}
    };

    let valor_cobrado_por_parcela = (info.valor_cobrado.clone() / info.quantidade_parcelas)
        .with_scale_round(2, bigdecimal::RoundingMode::Down);

    let mut data_vencimento = info.data_vencimento_primeira_parcela;

    for numero_parcela in 1..info.quantidade_parcelas {
        let parcela = crate::services::duplicata_parcela::criar(
            conn,
            NovaDuplicataParcela {
                duplicata_id: duplicata.id,
                data_vencimento,
                numero_parcela,
                valor_cobrado: valor_cobrado_por_parcela.clone(),
                valor_pago: BigDecimal::zero(),
                valor_multa: BigDecimal::zero(),
                valor_juros: BigDecimal::zero(),
                valor_desconto: BigDecimal::zero(),
                valor_aberto: valor_cobrado_por_parcela.clone(),
                status: "A".to_string(),
                data_ultimo_pagamento: None,
            },
        );
        let parcela = match parcela {
            Ok(parcela) => parcela,
            Err(err) => return Err(err),
        };

        let hist = crate::services::duplicata_parcela_hist::criar(
            conn,
            NovaDuplicataParcelaHist {
                duplicata_parcela_id: parcela.id,
                usuario_id: info.usuario_id,
                valor: valor_cobrado_por_parcela.clone(),
                valor_multa: BigDecimal::zero(),
                valor_juros: BigDecimal::zero(),
                valor_desconto: BigDecimal::zero(),
                tipo_lancamento: "L".to_string(),
                detalhes: None,
                data_movimento: info.data_lancamento,
            },
        );
        let _ = match hist {
            Ok(_) => {}
            Err(err) => return Err(err),
        };

        data_vencimento = data_vencimento
            .checked_add_months(chrono::Months::new(1))
            .unwrap();
    }

    let valor_ultima_parcela =
        info.valor_cobrado - (valor_cobrado_por_parcela * (info.quantidade_parcelas - 1));

    let parcela = crate::services::duplicata_parcela::criar(
        conn,
        NovaDuplicataParcela {
            duplicata_id: duplicata.id,
            data_vencimento,
            numero_parcela: info.quantidade_parcelas,
            valor_cobrado: valor_ultima_parcela.clone(),
            valor_pago: BigDecimal::zero(),
            valor_multa: BigDecimal::zero(),
            valor_juros: BigDecimal::zero(),
            valor_desconto: BigDecimal::zero(),
            valor_aberto: valor_ultima_parcela.clone(),
            status: "A".to_string(),
            data_ultimo_pagamento: None,
        },
    );
    let parcela = match parcela {
        Ok(parcela) => parcela,
        Err(err) => return Err(err),
    };

    let hist = crate::services::duplicata_parcela_hist::criar(
        conn,
        NovaDuplicataParcelaHist {
            duplicata_parcela_id: parcela.id,
            usuario_id: info.usuario_id,
            valor: valor_ultima_parcela,
            valor_multa: BigDecimal::zero(),
            valor_juros: BigDecimal::zero(),
            valor_desconto: BigDecimal::zero(),
            tipo_lancamento: "L".to_string(),
            detalhes: None,
            data_movimento: info.data_lancamento,
        },
    );
    match hist {
        Ok(_) => Ok(duplicata),
        Err(err) => Err(err),
    }
}

impl Handler<CriarComNParcelas> for DbActor {
    type Result = QueryResult<Duplicata>;

    fn handle(&mut self, info: CriarComNParcelas, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");

        conn.transaction(|mut t| {
            let info_salvar = InfoCriar {
                centro_custo_id: info.centro_custo_id,
                entidade_id: info.entidade_id,
                conta_id: info.conta_id,
                pessoa_id: info.pessoa_id,
                cliente_fornecedor_id: None,
                usuario_id: info.usuario_id,
                quantidade_parcelas: info.quantidade_parcelas,
                valor_cobrado: info.valor_cobrado,
                sinal: info.sinal,
                data_lancamento: info.data_lancamento,
                data_vencimento_primeira_parcela: info.data_vencimento_primeira_parcela,
                produtos: None,
            };

            salvar_duplicata_e_parcelas(&mut t, info_salvar)
        })
    }
}

impl Handler<CriarComNParcelasEMovimentacaoEstoque> for DbActor {
    type Result = QueryResult<Duplicata>;

    fn handle(
        &mut self,
        info: CriarComNParcelasEMovimentacaoEstoque,
        _: &mut Self::Context,
    ) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");

        conn.transaction(|mut t| {
            let mut valor_cobrado = BigDecimal::zero();
            for produto in info.produtos.clone() {
                valor_cobrado += produto.valor_cobrado;
            }

            let cliente_fornecedor = match_ok_return_err!(
                crate::services::cliente_fornecedor::pegar(&mut t, info.cliente_fornecedor_id)
            );

            let info_salvar = InfoCriar {
                centro_custo_id: info.centro_custo_id,
                entidade_id: info.entidade_id,
                conta_id: info.conta_id,
                pessoa_id: cliente_fornecedor.pessoa_id,
                cliente_fornecedor_id: Some(info.cliente_fornecedor_id),
                usuario_id: info.usuario_id,
                quantidade_parcelas: info.quantidade_parcelas,
                valor_cobrado,
                sinal: info.sinal,
                data_lancamento: info.data_lancamento,
                data_vencimento_primeira_parcela: info.data_vencimento_primeira_parcela,
                produtos: Some(info.produtos),
            };

            salvar_duplicata_e_parcelas(&mut t, info_salvar)
        })
    }
}

impl Handler<Pegar> for DbActor {
    type Result = QueryResult<Duplicata>;

    fn handle(&mut self, info: Pegar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::duplicata::pegar(&mut conn, info.id)
    }
}

impl Handler<Listar> for DbActor {
    type Result = QueryResult<Vec<Duplicata>>;

    fn handle(&mut self, info: Listar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::duplicata::listar_da_entidade(&mut conn, info.entidade_id)
    }
}

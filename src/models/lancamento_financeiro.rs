use crate::db::schema::lancamento_financeiros;
use diesel::{Insertable, Queryable};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Queryable, Serialize, Deserialize)]
#[diesel(table_name = lancamento_financeiros)]
pub struct LancamentoFinanceiro {
    pub id: i32,
    pub entidade_id: i32,
    pub forma_pagamento_id: i32,
    pub conta_id: i32,
    pub historico_id: i32,
    pub centro_custo_id: i32,
    pub duplicata_detalhe_id: i32,
    pub valor: bigdecimal::BigDecimal,
    pub sinal: i16,
    pub criado_as: chrono::NaiveDateTime,
}

#[derive(Debug, Clone, Insertable, Serialize, Deserialize)]
#[diesel(table_name = lancamento_financeiros)]
pub struct NovoLancamentoFinanceiro {
    pub entidade_id: i32,
    pub forma_pagamento_id: i32,
    pub conta_id: i32,
    pub historico_id: i32,
    pub centro_custo_id: i32,
    pub duplicata_detalhe_id: i32,
    pub valor: bigdecimal::BigDecimal,
    pub sinal: i16,
}

use crate::db::schema::duplicatas;
use diesel::{Insertable, Queryable};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Queryable, Serialize, Deserialize)]
#[diesel(table_name = duplicatas)]
pub struct Duplicata {
    pub id: i32,
    pub centro_custo_id: i32,
    pub entidade_id: i32,
    pub conta_id: i32,
    pub moeda_id: i32,
    pub pessoa_id: i32,
    pub usuario_id: i32,
    pub numero_parcelas: i16,
    pub numero_parcelas_abertas: i16,
    pub valor_cobrado: bigdecimal::BigDecimal,
    pub valor_pago: bigdecimal::BigDecimal,
    pub valor_multa: bigdecimal::BigDecimal,
    pub valor_juros: bigdecimal::BigDecimal,
    pub valor_desconto: bigdecimal::BigDecimal,
    pub valor_aberto: bigdecimal::BigDecimal,
    pub status: String,
    pub sinal: i16,
    pub data_lancamento: chrono::NaiveDate,
    pub data_ultimo_pagamento: Option<chrono::NaiveDate>,
    pub criado_as: chrono::NaiveDateTime,
}

#[derive(Debug, Insertable, Serialize, Deserialize)]
#[diesel(table_name = duplicatas)]
pub struct NovaDuplicata {
    pub centro_custo_id: i32,
    pub entidade_id: i32,
    pub conta_id: i32,
    pub moeda_id: i32,
    pub pessoa_id: i32,
    pub usuario_id: i32,
    pub numero_parcelas: i16,
    pub numero_parcelas_abertas: i16,
    pub valor_cobrado: bigdecimal::BigDecimal,
    pub valor_pago: bigdecimal::BigDecimal,
    pub valor_multa: bigdecimal::BigDecimal,
    pub valor_juros: bigdecimal::BigDecimal,
    pub valor_desconto: bigdecimal::BigDecimal,
    pub valor_aberto: bigdecimal::BigDecimal,
    pub status: String,
    pub sinal: i16,
    pub data_lancamento: chrono::NaiveDate,
    pub data_ultimo_pagamento: Option<chrono::NaiveDate>,
}

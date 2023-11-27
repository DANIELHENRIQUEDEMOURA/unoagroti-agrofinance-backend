use crate::db::schema::duplicata_parcelas;
use diesel::{Insertable, Queryable};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Queryable, Serialize, Deserialize)]
pub struct DuplicataParcela {
    pub id: i32,
    pub duplicata_id: i32,
    pub data_vencimento: chrono::NaiveDate,
    pub numero_parcela: i16,
    pub valor_cobrado: bigdecimal::BigDecimal,
    pub valor_pago: bigdecimal::BigDecimal,
    pub valor_multa: bigdecimal::BigDecimal,
    pub valor_juros: bigdecimal::BigDecimal,
    pub valor_desconto: bigdecimal::BigDecimal,
    pub valor_aberto: bigdecimal::BigDecimal,
    pub status: String,
    pub data_ultimo_pagamento: Option<chrono::NaiveDate>,
    pub criado_as: chrono::NaiveDateTime,
}

#[derive(Debug, Insertable, Serialize, Deserialize)]
#[diesel(table_name = duplicata_parcelas)]
pub struct NovaDuplicataParcela {
    pub duplicata_id: i32,
    pub data_vencimento: chrono::NaiveDate,
    pub numero_parcela: i16,
    pub valor_cobrado: bigdecimal::BigDecimal,
    pub valor_pago: bigdecimal::BigDecimal,
    pub valor_multa: bigdecimal::BigDecimal,
    pub valor_juros: bigdecimal::BigDecimal,
    pub valor_desconto: bigdecimal::BigDecimal,
    pub valor_aberto: bigdecimal::BigDecimal,
    pub status: String,
    pub data_ultimo_pagamento: Option<chrono::NaiveDate>,
}

#[derive(Debug, Clone, Queryable, Serialize, Deserialize)]
pub struct DuplicataParcelaFE {
    pub id: i32,
    pub centro_custo: String,
    pub pessoa: String,
    pub data_lancamento: chrono::NaiveDate,
    pub data_vencimento: chrono::NaiveDate,
    pub valor_cobrado: bigdecimal::BigDecimal,
    pub valor_aberto: bigdecimal::BigDecimal,
    pub status: String,
}

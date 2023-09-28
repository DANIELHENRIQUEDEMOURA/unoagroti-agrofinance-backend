use crate::db::schema::duplicata_parcela_hists;
use diesel::{Insertable, Queryable};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Queryable, Serialize, Deserialize)]
#[diesel(table_name = duplicata_parcela_hists)]
pub struct DuplicataParcelaHist {
    pub id: i32,
    pub duplicata_parcela_id: i32,
    pub usuario_id: i32,
    pub valor_cobrado: bigdecimal::BigDecimal,
    pub valor_pago: bigdecimal::BigDecimal,
    pub valor_multa: bigdecimal::BigDecimal,
    pub valor_juros: bigdecimal::BigDecimal,
    pub valor_desconto: bigdecimal::BigDecimal,
    pub status: String,
    pub tipo_lancamento: String,
    pub sinal: i16,
    pub detalhes: Option<String>,
    pub data_movimento: chrono::NaiveDate,
    pub criado_as: chrono::NaiveDateTime,
}

#[derive(Debug, Clone, Insertable, Serialize, Deserialize)]
#[diesel(table_name = duplicata_parcela_hists)]
pub struct NovaDuplicataParcelaHist {
    pub duplicata_parcela_id: i32,
    pub usuario_id: i32,
    pub valor_cobrado: bigdecimal::BigDecimal,
    pub valor_pago: bigdecimal::BigDecimal,
    pub valor_multa: bigdecimal::BigDecimal,
    pub valor_juros: bigdecimal::BigDecimal,
    pub valor_desconto: bigdecimal::BigDecimal,
    pub status: String,
    pub tipo_lancamento: String,
    pub sinal: i16,
    pub detalhes: Option<String>,
    pub data_movimento: chrono::NaiveDate,
}

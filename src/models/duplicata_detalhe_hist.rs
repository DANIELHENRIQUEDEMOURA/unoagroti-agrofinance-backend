use crate::db::schema::duplicata_detalhe_hists;
use diesel::{Insertable, Queryable};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Queryable, Serialize, Deserialize)]
#[diesel(table_name = duplicata_detalhe_hists)]
pub struct DuplicataDetalheHist {
    pub id: i32,
    pub duplicata_detalhe_id: i32,
    pub caixa_id: i32,
    pub usuario_id: i32,
    pub valor_pago: bigdecimal::BigDecimal,
    pub valor_multa: bigdecimal::BigDecimal,
    pub valor_juros: bigdecimal::BigDecimal,
    pub valor_desconto: bigdecimal::BigDecimal,
    pub sinal: i16,
    pub detalhes: Option<String>,
    pub data_movimento: chrono::NaiveDate,
    pub criado_as: chrono::NaiveDateTime,
}

#[derive(Debug, Clone, Insertable, Serialize, Deserialize)]
#[diesel(table_name = duplicata_detalhe_hists)]
pub struct NovaDuplicataDetalheHist {
    pub duplicata_detalhe_id: i32,
    pub caixa_id: i32,
    pub usuario_id: i32,
    pub valor_pago: bigdecimal::BigDecimal,
    pub valor_multa: bigdecimal::BigDecimal,
    pub valor_juros: bigdecimal::BigDecimal,
    pub valor_desconto: bigdecimal::BigDecimal,
    pub sinal: i16,
    pub detalhes: Option<String>,
    pub data_movimento: chrono::NaiveDate,
}

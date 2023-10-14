use crate::db::schema::estoque_produtos;
use diesel::{Insertable, Queryable};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Queryable, Serialize, Deserialize)]
#[diesel(table_name = estoque_produtos)]
pub struct EstoqueProduto {
    pub id: i32,
    pub duplicata_detalhe_id: Option<i32>,
    pub estoque_id: i32,
    pub produto_id: i32,
    pub quantidade: bigdecimal::BigDecimal,
    pub data: chrono::NaiveDate,
    pub sinal: i16,
    pub lancamento_manual: bool,
    pub criado_as: chrono::NaiveDateTime,
}

#[derive(Debug, Clone, Insertable, Serialize, Deserialize)]
#[diesel(table_name = estoque_produtos)]
pub struct NovoEstoqueProduto {
    pub duplicata_detalhe_id: Option<i32>,
    pub estoque_id: i32,
    pub produto_id: i32,
    pub quantidade: bigdecimal::BigDecimal,
    pub data: chrono::NaiveDate,
    pub sinal: i16,
    pub lancamento_manual: bool,
}

#[derive(Debug, Clone, Queryable, Serialize, Deserialize)]
#[diesel(table_name = usuarios)]
pub struct EstoqueProdutoFE {
    pub id: i32,
    pub estoque_id: i32,
    pub estoque: String,
    pub produto_id: i32,
    pub produto: String,
    pub quantidade: bigdecimal::BigDecimal,
    pub data: chrono::NaiveDate,
    pub sinal: i16,
    pub lancamento_manual: bool,
}

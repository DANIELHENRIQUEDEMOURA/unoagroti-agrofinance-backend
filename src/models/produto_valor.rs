use crate::db::schema::produto_valores;
use diesel::{
    sql_types::{Nullable, Numeric},
    Insertable, Queryable, QueryableByName,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Queryable, Serialize, Deserialize)]
pub struct ProdutoValor {
    pub id: i32,
    pub usuario_id: i32,
    pub produto_id: i32,
    pub cliente_fornecedor_id: Option<i32>,
    pub valor: bigdecimal::BigDecimal,
    pub data: chrono::NaiveDate,
}

#[derive(Debug, Clone, Insertable, Serialize, Deserialize)]
#[diesel(table_name = produto_valores)]
pub struct NovoProdutoValor {
    pub usuario_id: i32,
    pub produto_id: i32,
    pub cliente_fornecedor_id: Option<i32>,
    pub valor: bigdecimal::BigDecimal,
    pub data: chrono::NaiveDate,
}

#[derive(Debug, Clone, Serialize, Deserialize, QueryableByName)]
pub struct ProdutoValorMaisRecente {
    #[diesel(sql_type = Nullable<Numeric>)]
    pub media_ultimos_30_dias: Option<bigdecimal::BigDecimal>,
    #[diesel(sql_type = Nullable<Numeric>)]
    pub ultimo_valor: Option<bigdecimal::BigDecimal>,
}

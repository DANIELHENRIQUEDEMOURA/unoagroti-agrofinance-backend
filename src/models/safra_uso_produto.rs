use crate::db::schema::safra_uso_produtos;
use diesel::{Insertable, Queryable};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Queryable, Serialize, Deserialize)]
#[diesel(table_name = safra_uso_produtos)]
pub struct SafraUsoProduto {
    pub id: i32,
    pub safra_id: i32,
    pub pratica_agricola_id: i32,
    pub lancamento_baixa_estoque_id: i32,
    pub descricao: Option<String>,
}

#[derive(Debug, Clone, Insertable, Serialize, Deserialize)]
#[diesel(table_name = safra_uso_produtos)]
pub struct NovoSafraUsoProduto {
    pub safra_id: i32,
    pub pratica_agricola_id: i32,
    pub lancamento_baixa_estoque_id: i32,
    pub descricao: Option<String>,
}

#[derive(Debug, Clone, Queryable, Serialize, Deserialize)]
pub struct SafraUsoProdutoFE {
    pub id: i32,
    pub produto_id: i32,
    pub produto: String,
    pub estoque_id: i32,
    pub estoque: String,
    pub quantidade: bigdecimal::BigDecimal,
    pub data: chrono::NaiveDate,
}

#[derive(Debug, Clone, Queryable, Serialize, Deserialize)]
pub struct SafraUsoProdutoContagemPorPraticaAgricola {
    pub pratica_agricola_id: i32,
    pub contagem: i64,
}

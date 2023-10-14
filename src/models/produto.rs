use crate::db::schema::produtos;
use diesel::{Insertable, Queryable};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Queryable, Serialize, Deserialize)]
#[diesel(table_name = produtos)]
pub struct Produto {
    pub id: i32,
    pub tipo_id: i32,
    pub unidade_medida_id: i32,
    pub nome: String,
    pub descricao: Option<String>,
}

#[derive(Debug, Clone, Insertable, Serialize, Deserialize)]
#[diesel(table_name = produtos)]
pub struct NovoProduto {
    pub tipo_id: i32,
    pub unidade_medida_id: i32,
    pub nome: String,
    pub descricao: Option<String>,
}

#[derive(Debug, Clone, Queryable, Serialize, Deserialize)]
pub struct InfoProdutoMelhorEficienciaFE {
    pub pratica_agricola_id: i32,
    pub produto_plantando_id: i32,
    pub produto_usar_id: i32,
    pub peso_colhido: bigdecimal::BigDecimal,
    pub quantidade_por_ha: bigdecimal::BigDecimal,
}

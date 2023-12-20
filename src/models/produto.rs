use crate::db::schema::produtos;
use diesel::{sql_types::Numeric, Insertable, Queryable, QueryableByName};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Queryable, Serialize, Deserialize)]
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

#[derive(Debug, Clone, Serialize, Deserialize, QueryableByName)]
pub struct InfoProdutoMelhorEficienciaTecnicaFinanceiraFE {
    #[diesel(sql_type = Numeric)]
    pub peso_colhido: bigdecimal::BigDecimal,
    #[diesel(sql_type = Numeric)]
    pub quantidade_por_ha: bigdecimal::BigDecimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InfoProdutoMelhorEficienciaFE {
    pub pratica_agricola_id: i32,
    pub produto_plantado_id: i32,
    pub produto_usar_id: i32,
    pub info_eficiencia: Vec<InfoProdutoMelhorEficienciaTecnicaFinanceiraFE>,
    pub quantidade_rec_financeira: bigdecimal::BigDecimal,
    pub quantidade_rec_tecnica: bigdecimal::BigDecimal,
    pub custo_rec_financeira: bigdecimal::BigDecimal,
    pub custo_rec_tecnica: bigdecimal::BigDecimal,
    pub custo_defasadao: bool,
}

#[derive(Debug, Clone, Queryable, Serialize, Deserialize)]
pub struct ProdutoFE {
    pub id: i32,
    pub tipo_id: i32,
    pub unidade_medida_id: i32,
    pub unidade_medida_nome: String,
    pub unidade_medida_chave: Option<String>,
    pub nome: String,
    pub descricao: Option<String>,
}

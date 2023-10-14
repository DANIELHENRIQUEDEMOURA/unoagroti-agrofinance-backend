use crate::db::schema::cliente_fornecedores;
use diesel::{
    sql_types::{Integer, Nullable, Text},
    Insertable, Queryable, QueryableByName,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Queryable, Serialize, Deserialize)]
#[diesel(table_name = cliente_fornecedores)]
pub struct ClienteFornecedor {
    pub id: i32,
    pub pessoa_id: i32,
    pub inscricao_estadual: Option<String>,
    pub inscricao_municipal: Option<String>,
}

#[derive(Debug, Clone, Insertable, Serialize, Deserialize)]
#[diesel(table_name = cliente_fornecedores)]
pub struct NovoClienteFornecedor {
    pub pessoa_id: i32,
    pub inscricao_estadual: Option<String>,
    pub inscricao_municipal: Option<String>,
}

#[derive(Debug, Clone, Queryable, QueryableByName, Serialize, Deserialize)]
pub struct ClienteFornecedorFE {
    #[diesel(sql_type = Integer)]
    pub id: i32,

    #[diesel(sql_type = Text)]
    pub nome: String,

    #[diesel(sql_type = Nullable<Text>)]
    pub cpf: Option<String>,

    #[diesel(sql_type = Nullable<Text>)]
    pub cnpj: Option<String>,

    #[diesel(sql_type = Nullable<Text>)]
    pub inscricao_estadual: Option<String>,

    #[diesel(sql_type = Nullable<Text>)]
    pub inscricao_municipal: Option<String>,
}

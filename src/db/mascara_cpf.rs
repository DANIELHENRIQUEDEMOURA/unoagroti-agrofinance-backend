use diesel::{
    backend::Backend,
    deserialize::{self, FromSql},
    sql_types::Text,
    Queryable,
};

pub struct MascaraCpf(String);

impl Into<String> for MascaraCpf {
    fn into(self) -> String {
        self.0
    }
}

impl<DB> Queryable<Text, DB> for MascaraCpf
where
    DB: Backend,
    String: FromSql<Text, DB>,
{
    type Row = String;

    fn build(s: String) -> deserialize::Result<Self> {
        Ok(MascaraCpf(cpf_cnpj::cpf::mask(&s)))
    }
}

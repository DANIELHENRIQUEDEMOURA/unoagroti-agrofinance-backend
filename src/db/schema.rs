// @generated automatically by Diesel CLI.

diesel::table! {
    agencias (id) {
        id -> Int4,
        banco_id -> Int4,
        codigo -> Int4,
        digito -> Int4,
    }
}

diesel::table! {
    bancos (id) {
        id -> Int4,
        codigo -> Int4,
        #[max_length = 50]
        nome -> Varchar,
    }
}

diesel::table! {
    centro_custos (id) {
        id -> Int4,
        entidade_id -> Int4,
        centro_custo_id -> Nullable<Int4>,
        #[max_length = 50]
        nome -> Varchar,
        #[max_length = 255]
        descricao -> Nullable<Varchar>,
    }
}

diesel::table! {
    cliente_fornecedores (id) {
        id -> Int4,
        pessoa_id -> Int4,
        #[max_length = 20]
        inscricao_estadual -> Nullable<Varchar>,
        #[max_length = 20]
        inscricao_municipal -> Nullable<Varchar>,
    }
}

diesel::table! {
    conta_bancarias (id) {
        id -> Int4,
        entidade_id -> Int4,
        conta_id -> Int4,
        agencia_id -> Int4,
        numero -> Int4,
        digito -> Int4,
        deletado_as -> Nullable<Timestamp>,
    }
}

diesel::table! {
    contas (id) {
        id -> Int4,
        entidade_id -> Int4,
        #[max_length = 50]
        nome -> Varchar,
        deletado_as -> Nullable<Timestamp>,
    }
}

diesel::table! {
    duplicata_detalhes (id) {
        id -> Int4,
        duplicata_id -> Int4,
        produto_id -> Int4,
    }
}

diesel::table! {
    duplicata_parcela_hists (id) {
        id -> Int4,
        duplicata_parcela_id -> Int4,
        usuario_id -> Int4,
        valor_cobrado -> Numeric,
        valor_pago -> Numeric,
        valor_multa -> Numeric,
        valor_juros -> Numeric,
        valor_desconto -> Numeric,
        #[max_length = 1]
        status -> Bpchar,
        #[max_length = 1]
        tipo_lancamento -> Bpchar,
        sinal -> Int2,
        detalhes -> Nullable<Text>,
        data_movimento -> Date,
        criado_as -> Timestamp,
    }
}

diesel::table! {
    duplicata_parcelas (id) {
        id -> Int4,
        duplicata_id -> Int4,
        data_vencimento -> Date,
        numero_parcela -> Int2,
        valor_cobrado -> Numeric,
        valor_pago -> Numeric,
        valor_multa -> Numeric,
        valor_juros -> Numeric,
        valor_desconto -> Numeric,
        valor_aberto -> Numeric,
        #[max_length = 1]
        status -> Bpchar,
        criado_as -> Timestamp,
    }
}

diesel::table! {
    duplicatas (id) {
        id -> Int4,
        centro_custo_id -> Int4,
        entidade_id -> Int4,
        conta_id -> Int4,
        moeda_id -> Int4,
        pessoa_id -> Int4,
        usuario_id -> Int4,
        numero_parcelas -> Int2,
        numero_parcelas_abertas -> Int2,
        valor_cobrado -> Numeric,
        valor_pago -> Numeric,
        valor_multa -> Numeric,
        valor_juros -> Numeric,
        valor_desconto -> Numeric,
        valor_aberto -> Numeric,
        #[max_length = 1]
        status -> Bpchar,
        sinal -> Int2,
        data_lancamento -> Date,
        data_ultimo_pagamento -> Nullable<Date>,
        criado_as -> Timestamp,
    }
}

diesel::table! {
    emails (id) {
        id -> Int4,
        pessoa_id -> Int4,
        email -> Varchar,
        eh_principal -> Bool,
    }
}

diesel::table! {
    entidades (id) {
        id -> Int4,
        pessoa_id -> Int4,
    }
}

diesel::table! {
    estados (id) {
        id -> Int4,
        #[max_length = 50]
        nome -> Varchar,
        #[max_length = 2]
        sigla -> Varchar,
        codigo_ibge -> Int4,
    }
}

diesel::table! {
    estoque_produtos (id) {
        id -> Int4,
        duplicata_detalhe_id -> Nullable<Int4>,
        estoque_id -> Int4,
        produto_id -> Int4,
        quantidade -> Numeric,
        data -> Date,
        sinal -> Int2,
        lancamento_manual -> Bool,
        criado_as -> Timestamp,
    }
}

diesel::table! {
    estoques (id) {
        id -> Int4,
        entidade_id -> Int4,
        #[max_length = 100]
        nome -> Varchar,
    }
}

diesel::table! {
    fazendas (id) {
        id -> Int4,
        responsavel_id -> Int4,
        #[max_length = 100]
        nome -> Varchar,
    }
}

diesel::table! {
    moedas (id) {
        id -> Int4,
        #[max_length = 20]
        nome -> Varchar,
        #[max_length = 20]
        nome_plural -> Varchar,
        #[max_length = 5]
        sigla -> Varchar,
    }
}

diesel::table! {
    municipios (id) {
        id -> Int4,
        estado_id -> Int4,
        #[max_length = 50]
        nome -> Varchar,
        codigo_ibge -> Int4,
    }
}

diesel::table! {
    pessoa_fisicas (id) {
        id -> Int4,
        pessoa_id -> Int4,
        #[max_length = 100]
        sobrenome -> Varchar,
        #[max_length = 11]
        cpf -> Varchar,
    }
}

diesel::table! {
    pessoa_juridicas (id) {
        id -> Int4,
        pessoa_id -> Int4,
        #[max_length = 100]
        razao_social -> Varchar,
        #[max_length = 14]
        cnpj -> Varchar,
    }
}

diesel::table! {
    pessoas (id) {
        id -> Int4,
        #[max_length = 100]
        nome -> Varchar,
        data_nascimento -> Nullable<Date>,
        criado_as -> Timestamp,
    }
}

diesel::table! {
    produto_valores (id) {
        id -> Int4,
        usuario_id -> Int4,
        produto_id -> Int4,
        cliente_fornecedor_id -> Nullable<Int4>,
        valor -> Numeric,
        data -> Date,
    }
}

diesel::table! {
    produtos (id) {
        id -> Int4,
        tipo_id -> Int4,
        unidade_medida_id -> Int4,
        #[max_length = 100]
        nome -> Varchar,
        descricao -> Nullable<Varchar>,
    }
}

diesel::table! {
    safra_uso_produtos (id) {
        id -> Int4,
        safra_id -> Int4,
        pratica_agricola_id -> Int4,
        lancamento_baixa_estoque_id -> Int4,
        descricao -> Nullable<Text>,
    }
}

diesel::table! {
    safras (id) {
        id -> Int4,
        entidade_id -> Int4,
        periodo_agricola_id -> Int4,
        sistema_manejo_id -> Int4,
        fazenda_id -> Int4,
        centro_custo_id -> Int4,
        produto_plantado_id -> Int4,
        #[max_length = 50]
        talhao -> Varchar,
        area_he -> Numeric,
        data_plantio -> Nullable<Date>,
        data_colheita -> Nullable<Date>,
        peso_colhido -> Nullable<Numeric>,
    }
}

diesel::table! {
    telefones (id) {
        id -> Int4,
        pessoa_id -> Int4,
        #[max_length = 11]
        numero_com_ddd -> Varchar,
        eh_principal -> Bool,
        modificado_as -> Timestamp,
    }
}

diesel::table! {
    tipos (id) {
        id -> Int4,
        #[max_length = 50]
        tipo -> Varchar,
        #[max_length = 50]
        nome -> Varchar,
        descricao -> Nullable<Text>,
        #[max_length = 100]
        caminho_arquivo -> Nullable<Varchar>,
        #[max_length = 30]
        chave -> Nullable<Varchar>,
        ordem -> Nullable<Int4>,
        deletado_as -> Nullable<Timestamp>,
    }
}

diesel::table! {
    usuario_configuracoes (usuario_id, chave) {
        usuario_id -> Int4,
        #[max_length = 30]
        chave -> Varchar,
        #[max_length = 50]
        valor -> Varchar,
    }
}

diesel::table! {
    usuario_entidades (usuario_id, entidade_id) {
        usuario_id -> Int4,
        entidade_id -> Int4,
    }
}

diesel::table! {
    usuarios (id) {
        id -> Int4,
        pessoa_id -> Int4,
        #[max_length = 60]
        login -> Varchar,
        #[max_length = 128]
        senha -> Varchar,
        ultimo_acesso -> Nullable<Timestamp>,
        ultima_mundaca_senha -> Timestamp,
        criado_as -> Timestamp,
        deletado_as -> Nullable<Timestamp>,
    }
}

diesel::joinable!(agencias -> bancos (banco_id));
diesel::joinable!(centro_custos -> entidades (entidade_id));
diesel::joinable!(cliente_fornecedores -> pessoas (pessoa_id));
diesel::joinable!(conta_bancarias -> agencias (agencia_id));
diesel::joinable!(conta_bancarias -> contas (conta_id));
diesel::joinable!(conta_bancarias -> entidades (entidade_id));
diesel::joinable!(contas -> entidades (entidade_id));
diesel::joinable!(duplicata_detalhes -> duplicatas (duplicata_id));
diesel::joinable!(duplicata_detalhes -> produtos (produto_id));
diesel::joinable!(duplicata_parcela_hists -> duplicata_parcelas (duplicata_parcela_id));
diesel::joinable!(duplicata_parcela_hists -> usuarios (usuario_id));
diesel::joinable!(duplicata_parcelas -> duplicatas (duplicata_id));
diesel::joinable!(duplicatas -> centro_custos (centro_custo_id));
diesel::joinable!(duplicatas -> contas (conta_id));
diesel::joinable!(duplicatas -> entidades (entidade_id));
diesel::joinable!(duplicatas -> moedas (moeda_id));
diesel::joinable!(duplicatas -> pessoas (pessoa_id));
diesel::joinable!(duplicatas -> usuarios (usuario_id));
diesel::joinable!(emails -> pessoas (pessoa_id));
diesel::joinable!(entidades -> pessoas (pessoa_id));
diesel::joinable!(estoque_produtos -> duplicata_detalhes (duplicata_detalhe_id));
diesel::joinable!(estoque_produtos -> estoques (estoque_id));
diesel::joinable!(estoque_produtos -> produtos (produto_id));
diesel::joinable!(estoques -> entidades (entidade_id));
diesel::joinable!(fazendas -> pessoas (responsavel_id));
diesel::joinable!(municipios -> estados (estado_id));
diesel::joinable!(pessoa_fisicas -> pessoas (pessoa_id));
diesel::joinable!(pessoa_juridicas -> pessoas (pessoa_id));
diesel::joinable!(produto_valores -> cliente_fornecedores (cliente_fornecedor_id));
diesel::joinable!(produto_valores -> produtos (produto_id));
diesel::joinable!(produto_valores -> usuarios (usuario_id));
diesel::joinable!(safra_uso_produtos -> estoque_produtos (lancamento_baixa_estoque_id));
diesel::joinable!(safra_uso_produtos -> safras (safra_id));
diesel::joinable!(safra_uso_produtos -> tipos (pratica_agricola_id));
diesel::joinable!(safras -> centro_custos (centro_custo_id));
diesel::joinable!(safras -> entidades (entidade_id));
diesel::joinable!(safras -> fazendas (fazenda_id));
diesel::joinable!(safras -> produtos (produto_plantado_id));
diesel::joinable!(telefones -> pessoas (pessoa_id));
diesel::joinable!(usuario_configuracoes -> usuarios (usuario_id));
diesel::joinable!(usuario_entidades -> entidades (entidade_id));
diesel::joinable!(usuario_entidades -> usuarios (usuario_id));
diesel::joinable!(usuarios -> pessoas (pessoa_id));

diesel::allow_tables_to_appear_in_same_query!(
    agencias,
    bancos,
    centro_custos,
    cliente_fornecedores,
    conta_bancarias,
    contas,
    duplicata_detalhes,
    duplicata_parcela_hists,
    duplicata_parcelas,
    duplicatas,
    emails,
    entidades,
    estados,
    estoque_produtos,
    estoques,
    fazendas,
    moedas,
    municipios,
    pessoa_fisicas,
    pessoa_juridicas,
    pessoas,
    produto_valores,
    produtos,
    safra_uso_produtos,
    safras,
    telefones,
    tipos,
    usuario_configuracoes,
    usuario_entidades,
    usuarios,
);

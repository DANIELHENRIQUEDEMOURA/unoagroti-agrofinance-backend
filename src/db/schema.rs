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
        nome -> Varchar,
    }
}

diesel::table! {
    caixas (id) {
        id -> Int4,
        conta_id -> Int4,
        entidade_id -> Int4,
        nome -> Varchar,
        data -> Date,
        criado_as -> Timestamp,
    }
}

diesel::table! {
    centro_custos (id) {
        id -> Int4,
        entidade_id -> Int4,
        centro_custo_id -> Nullable<Int4>,
        nome -> Varchar,
        descricao -> Nullable<Varchar>,
    }
}

diesel::table! {
    clientes (id) {
        id -> Int4,
        pessoa_id -> Int4,
        inscricao_estadual -> Nullable<Varchar>,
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
        nome -> Varchar,
        deletado_as -> Nullable<Timestamp>,
    }
}

diesel::table! {
    depreciacao_itens (id) {
        id -> Int4,
        depreciacao_patrimonio_hist_id -> Int4,
        patrimonio_item_id -> Int4,
        valor_anterior -> Numeric,
        valor_novo -> Numeric,
    }
}

diesel::table! {
    depreciacao_patrimonio_hists (id) {
        id -> Int4,
        entidade_id -> Int4,
        depreciacao_patrimonio_id -> Int4,
        ano -> Int4,
        mes -> Int4,
        percentual -> Int4,
        valor_depreciado -> Numeric,
        data_movimento -> Nullable<Date>,
        criado_as -> Timestamp,
    }
}

diesel::table! {
    depreciacao_patrimonios (id) {
        id -> Int4,
        patrimonio_subgrupo_id -> Int4,
        data_inicio -> Date,
        data_fim -> Nullable<Date>,
        percentual -> Int4,
    }
}

diesel::table! {
    duplicata_detalhe_hists (id) {
        id -> Int4,
        duplicata_detalhe_id -> Int4,
        caixa_id -> Int4,
        usuario_id -> Int4,
        valor_pago -> Numeric,
        valor_multa -> Numeric,
        valor_juros -> Numeric,
        valor_desconto -> Numeric,
        sinal -> Int2,
        detalhes -> Nullable<Text>,
        data_movimento -> Date,
        criado_as -> Timestamp,
    }
}

diesel::table! {
    duplicata_detalhes (id) {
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
        operacao_id -> Int4,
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
        status -> Bpchar,
        sinal -> Int2,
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
        nome -> Varchar,
        sigla -> Varchar,
        codigo_ibge -> Int4,
    }
}

diesel::table! {
    estoque_produtos (id) {
        id -> Int4,
        entidade_id -> Int4,
        duplicata_detalhe_id -> Int4,
        estoque_id -> Int4,
        produto_id -> Int4,
        quantidade -> Int4,
        data -> Date,
        sinal -> Int2,
    }
}

diesel::table! {
    estoques (id) {
        id -> Int4,
        entidade_id -> Int4,
        nome -> Varchar,
    }
}

diesel::table! {
    fazendas (id) {
        id -> Int4,
        responsavel_id -> Int4,
        nome -> Varchar,
    }
}

diesel::table! {
    fornecedores (id) {
        id -> Int4,
        pessoa_id -> Int4,
        inscricao_estadual -> Nullable<Varchar>,
        inscricao_municipal -> Nullable<Varchar>,
    }
}

diesel::table! {
    historicos (id) {
        id -> Int4,
        entidade_id -> Int4,
        nome -> Varchar,
        nome_sucinto -> Varchar,
        bancario -> Bool,
        deletado_as -> Nullable<Timestamp>,
    }
}

diesel::table! {
    lancamento_financeiros (id) {
        id -> Int4,
        entidade_id -> Int4,
        forma_pagamento_id -> Int4,
        conta_id -> Int4,
        historico_id -> Int4,
        centro_custo_id -> Int4,
        duplicata_detalhe_id -> Int4,
        valor -> Numeric,
        sinal -> Int2,
        criado_as -> Timestamp,
    }
}

diesel::table! {
    moedas (id) {
        id -> Int4,
        nome -> Varchar,
        nome_plural -> Varchar,
        sigla -> Varchar,
    }
}

diesel::table! {
    municipios (id) {
        id -> Int4,
        estado_id -> Int4,
        nome -> Varchar,
        codigo_ibge -> Int4,
    }
}

diesel::table! {
    operacao_variacoes (entidade_id, operacao_passiva_id, operacao_ativa_id) {
        entidade_id -> Int4,
        operacao_passiva_id -> Int4,
        operacao_ativa_id -> Int4,
    }
}

diesel::table! {
    operacoes (id) {
        id -> Int4,
        operacao_origem_id -> Nullable<Int4>,
        entidade_id -> Int4,
        forma_gerar_numeracao_id -> Int4,
        nome -> Varchar,
        integrar_financeiro -> Bool,
        invisivel -> Bool,
        gerar_historico -> Bool,
        criado_as -> Timestamp,
        modificado_as -> Timestamp,
        deletado_as -> Nullable<Timestamp>,
    }
}

diesel::table! {
    patrimonio_grupos (id) {
        id -> Int4,
        entidade_id -> Int4,
        nome -> Varchar,
    }
}

diesel::table! {
    patrimonio_itens (id) {
        id -> Int4,
        entidade_id -> Int4,
        patrimonio_subgrupo_id -> Int4,
        nome -> Varchar,
        valor_atual -> Numeric,
        data_fim -> Nullable<Date>,
        deprecia -> Bool,
    }
}

diesel::table! {
    patrimonio_subgrupos (id) {
        id -> Int4,
        patrimonio_grupo_id -> Int4,
        d_conta_credito_id -> Int4,
        d_conta_debido_id -> Int4,
        d_historico_id -> Int4,
        d_operacao_id -> Int4,
        p_conta_credito_id -> Nullable<Int4>,
        p_conta_debido_id -> Nullable<Int4>,
        p_historico_id -> Nullable<Int4>,
        p_operacao_id -> Nullable<Int4>,
        nome -> Varchar,
        deletado_as -> Nullable<Timestamp>,
    }
}

diesel::table! {
    pessoa_fisicas (id) {
        id -> Int4,
        pessoa_id -> Int4,
        sobrenome -> Varchar,
        cpf -> Varchar,
    }
}

diesel::table! {
    pessoa_juridicas (id) {
        id -> Int4,
        pessoa_id -> Int4,
        razao_social -> Varchar,
        cnpj -> Varchar,
    }
}

diesel::table! {
    pessoas (id) {
        id -> Int4,
        nome -> Varchar,
        data_nascimento -> Nullable<Date>,
        criado_as -> Timestamp,
    }
}

diesel::table! {
    produto_forma_aplicacoes (id) {
        id -> Int4,
        produto_id -> Int4,
        quantidade -> Int4,
        unidade_medida -> Varchar,
        quantidade_por -> Int4,
        unidade_medida_por -> Varchar,
    }
}

diesel::table! {
    produto_valores (id) {
        id -> Int4,
        usuario_id -> Int4,
        produto_id -> Int4,
        fonte_valor_id -> Int4,
        cliente_id -> Nullable<Int4>,
        fornecedor_id -> Nullable<Int4>,
        valor -> Numeric,
        data -> Date,
    }
}

diesel::table! {
    produtos (id) {
        id -> Int4,
        tipo_id -> Int4,
        nome -> Varchar,
        descricao -> Nullable<Varchar>,
        quantidade -> Int4,
        unidade_medida -> Varchar,
    }
}

diesel::table! {
    safra_uso_produtos (id) {
        id -> Int4,
        safra_id -> Int4,
        produto_forma_aplicacao_id -> Int4,
        lancamento_baixa_estoque_id -> Int4,
        descricao -> Nullable<Text>,
        quantidade -> Int4,
        data -> Date,
        criado_as -> Timestamp,
    }
}

diesel::table! {
    safras (id) {
        id -> Int4,
        entidade_id -> Int4,
        fazenda_id -> Int4,
        centro_custo_id -> Int4,
        produto_plantado_id -> Int4,
        talhao -> Varchar,
        area_ha -> Numeric,
        data_plantio -> Nullable<Date>,
        data_colheita -> Nullable<Date>,
    }
}

diesel::table! {
    telefones (id) {
        id -> Int4,
        pessoa_id -> Int4,
        numero_com_ddd -> Varchar,
        eh_principal -> Bool,
    }
}

diesel::table! {
    tipos (id) {
        id -> Int4,
        tipo -> Varchar,
        nome -> Varchar,
        chave -> Nullable<Varchar>,
        deletado_as -> Nullable<Timestamp>,
    }
}

diesel::table! {
    usuario_configuracoes (usuario_id, chave) {
        usuario_id -> Int4,
        chave -> Varchar,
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
        login -> Varchar,
        senha -> Varchar,
        ultimo_acesso -> Nullable<Timestamp>,
        ultima_mundaca_senha -> Timestamp,
        criado_as -> Timestamp,
        deletado_as -> Nullable<Timestamp>,
    }
}

diesel::joinable!(agencias -> bancos (banco_id));
diesel::joinable!(caixas -> contas (conta_id));
diesel::joinable!(caixas -> entidades (entidade_id));
diesel::joinable!(centro_custos -> entidades (entidade_id));
diesel::joinable!(clientes -> pessoas (pessoa_id));
diesel::joinable!(conta_bancarias -> agencias (agencia_id));
diesel::joinable!(conta_bancarias -> contas (conta_id));
diesel::joinable!(conta_bancarias -> entidades (entidade_id));
diesel::joinable!(contas -> entidades (entidade_id));
diesel::joinable!(depreciacao_itens -> depreciacao_patrimonio_hists (depreciacao_patrimonio_hist_id));
diesel::joinable!(depreciacao_itens -> patrimonio_itens (patrimonio_item_id));
diesel::joinable!(depreciacao_patrimonio_hists -> depreciacao_patrimonios (depreciacao_patrimonio_id));
diesel::joinable!(depreciacao_patrimonio_hists -> entidades (entidade_id));
diesel::joinable!(depreciacao_patrimonios -> patrimonio_subgrupos (patrimonio_subgrupo_id));
diesel::joinable!(duplicata_detalhe_hists -> caixas (caixa_id));
diesel::joinable!(duplicata_detalhe_hists -> duplicata_detalhes (duplicata_detalhe_id));
diesel::joinable!(duplicata_detalhe_hists -> usuarios (usuario_id));
diesel::joinable!(duplicata_detalhes -> duplicatas (duplicata_id));
diesel::joinable!(duplicatas -> centro_custos (centro_custo_id));
diesel::joinable!(duplicatas -> contas (conta_id));
diesel::joinable!(duplicatas -> entidades (entidade_id));
diesel::joinable!(duplicatas -> moedas (moeda_id));
diesel::joinable!(duplicatas -> operacoes (operacao_id));
diesel::joinable!(duplicatas -> pessoas (pessoa_id));
diesel::joinable!(duplicatas -> usuarios (usuario_id));
diesel::joinable!(emails -> pessoas (pessoa_id));
diesel::joinable!(entidades -> pessoas (pessoa_id));
diesel::joinable!(estoque_produtos -> duplicata_detalhes (duplicata_detalhe_id));
diesel::joinable!(estoque_produtos -> entidades (entidade_id));
diesel::joinable!(estoque_produtos -> estoques (estoque_id));
diesel::joinable!(estoque_produtos -> produtos (produto_id));
diesel::joinable!(estoques -> entidades (entidade_id));
diesel::joinable!(fazendas -> pessoas (responsavel_id));
diesel::joinable!(fornecedores -> pessoas (pessoa_id));
diesel::joinable!(lancamento_financeiros -> centro_custos (centro_custo_id));
diesel::joinable!(lancamento_financeiros -> contas (conta_id));
diesel::joinable!(lancamento_financeiros -> duplicata_detalhes (duplicata_detalhe_id));
diesel::joinable!(lancamento_financeiros -> entidades (entidade_id));
diesel::joinable!(lancamento_financeiros -> historicos (historico_id));
diesel::joinable!(lancamento_financeiros -> tipos (forma_pagamento_id));
diesel::joinable!(municipios -> estados (estado_id));
diesel::joinable!(operacao_variacoes -> entidades (entidade_id));
diesel::joinable!(operacoes -> entidades (entidade_id));
diesel::joinable!(operacoes -> tipos (forma_gerar_numeracao_id));
diesel::joinable!(patrimonio_grupos -> entidades (entidade_id));
diesel::joinable!(patrimonio_itens -> entidades (entidade_id));
diesel::joinable!(patrimonio_itens -> patrimonio_subgrupos (patrimonio_subgrupo_id));
diesel::joinable!(patrimonio_subgrupos -> patrimonio_grupos (patrimonio_grupo_id));
diesel::joinable!(pessoa_fisicas -> pessoas (pessoa_id));
diesel::joinable!(pessoa_juridicas -> pessoas (pessoa_id));
diesel::joinable!(produto_forma_aplicacoes -> produtos (produto_id));
diesel::joinable!(produto_valores -> clientes (cliente_id));
diesel::joinable!(produto_valores -> fornecedores (fornecedor_id));
diesel::joinable!(produto_valores -> produtos (produto_id));
diesel::joinable!(produto_valores -> tipos (fonte_valor_id));
diesel::joinable!(produto_valores -> usuarios (usuario_id));
diesel::joinable!(produtos -> tipos (tipo_id));
diesel::joinable!(safra_uso_produtos -> estoque_produtos (lancamento_baixa_estoque_id));
diesel::joinable!(safra_uso_produtos -> produto_forma_aplicacoes (produto_forma_aplicacao_id));
diesel::joinable!(safra_uso_produtos -> safras (safra_id));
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
    caixas,
    centro_custos,
    clientes,
    conta_bancarias,
    contas,
    depreciacao_itens,
    depreciacao_patrimonio_hists,
    depreciacao_patrimonios,
    duplicata_detalhe_hists,
    duplicata_detalhes,
    duplicatas,
    emails,
    entidades,
    estados,
    estoque_produtos,
    estoques,
    fazendas,
    fornecedores,
    historicos,
    lancamento_financeiros,
    moedas,
    municipios,
    operacao_variacoes,
    operacoes,
    patrimonio_grupos,
    patrimonio_itens,
    patrimonio_subgrupos,
    pessoa_fisicas,
    pessoa_juridicas,
    pessoas,
    produto_forma_aplicacoes,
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

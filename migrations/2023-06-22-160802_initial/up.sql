create or replace function trigger_set_criado_as()
returns trigger as $$
begin
  new.criado_as = now();
  return new;
end;
$$ language plpgsql;

create or replace function trigger_set_modificado_as()
returns trigger as $$
begin
  new.modificado_as = now();
  return new;
end;
$$ language plpgsql;

create or replace function limpa_numero(string text)
returns text as $$
begin
  return ltrim(regexp_replace(string, '[^0-9]', '', 'g'), '0');
end;
$$ language plpgsql;

create or replace function trigger_limpa_cpf()
returns trigger as $$
begin
  new.cpf := limpa_numero(new.cpf);
  return new;
end;
$$ language plpgsql;

create or replace function trigger_limpa_cnpj()
returns trigger as $$
begin
  new.cnpj := limpa_numero(new.cnpj);
  return new;
end;
$$ language plpgsql;

create table estados (
    id serial not null primary key,
    nome varchar(50) not null,
    sigla varchar(2) not null unique
);

create table municipios (
    id serial not null primary key,
    estado_id integer not null references estados(id),
    nome varchar(50) not null
);

create table tipos (
    id serial not null primary key,
    tipo varchar(50) not null,
    nome varchar(50) not null,
    descricao text,
    chave varchar(30),
    ordem integer,
    deletado_as timestamp without time zone
);
create unique index uk_tipos_tipo_chave on tipos (tipo, chave) where chave is not null;

insert into tipos (tipo, nome, descricao, chave, ordem) values
('FORMA_PAGAMENTO', 'Dinheiro', null, 'DINHEIRO', null),
('PRODUTO_TIPO', 'Adubo', null, null, null),
('PRODUTO_TIPO', 'Inseticida', null, null, null),
('PRODUTO_TIPO', 'Semente', null, 'SEMENTE', null),
('PRODUTO_TIPO', 'Fungicidas', null, null, null),
('PRODUTO_TIPO', 'Herbicidas', null, null, null),
('PERIODO_AGRICOLA', 'Plantio de Primavera', null, null, null),
('PERIODO_AGRICOLA', 'Plantio de Verão', null, null, null),
('PERIODO_AGRICOLA', 'Plantio de Outono/Inverno', null, null, null),
('SISTEMA_MANEJO', 'Convencional', null, null, null),
('SISTEMA_MANEJO', 'Biológico', null, null, null),
('SISTEMA_MANEJO', 'Bio agrícola', null, null, null),
('PRATICAS_AGRICOLAS', 'Dessecação (Herbicida Pré Emergente)', 'Controlar as ervas daninhas antes do plantio', null, 1),
('PRATICAS_AGRICOLAS', 'TS', 'Boa germinação e proteção das plantas', null, 2),
('PRATICAS_AGRICOLAS', 'Adubação de Base', 'Fornece os nutrientes necessários para o desenvolvimento saudável das plantas desde o início', null, 3),
('PRATICAS_AGRICOLAS', 'Adubação de Cobertura', 'Complementa a nutrição das plantas ao longo do ciclo de cultivo', null, 4),
('PRATICAS_AGRICOLAS', 'Dessecação (Herbicida Pós Emergente)', 'Controla as ervas daninhas que já estão presentes na lavoura', null, 5),
('OPERACAO_FORMA_GERAR_NUMERACAO', 'Informado pelo usuário', null, 'USUARIO', null),
('OPERACAO_FORMA_GERAR_NUMERACAO', 'Sequencial', null, 'SEQUENCIAL', null),
('OPERACAO_FORMA_GERAR_NUMERACAO', 'Sequencial (por ano)', null, 'SEQUENCIAL_POR_ANO', null),
('UNIDADE_MEDIDA', 'Comprimento (M, KM)', null, 'COMPRIMENTO', null),
('UNIDADE_MEDIDA', 'Capacidade (L)', null, 'CAPACIDADE', null),
('UNIDADE_MEDIDA', 'Massa (G, KG)', null, 'MASSA', null);

create table pessoas (
    id serial not null primary key,
    nome varchar(100) not null,
    data_nascimento date,
    criado_as timestamp without time zone not null
);
create trigger set_criado_as before insert on pessoas for each row execute procedure trigger_set_criado_as();
insert into pessoas (nome) values ('Root'), ('Lucas'), ('Teste entidade 1'), ('Teste entidade 2'), ('Unochapecó');

create table pessoa_fisicas (
    id serial not null primary key,
    pessoa_id integer not null references pessoas(id),
    sobrenome varchar(100) not null,
    cpf varchar(11) not null unique
);
create trigger limpa_cpf before insert on pessoa_fisicas for each row execute procedure trigger_limpa_cpf();
insert into pessoa_fisicas (pessoa_id, sobrenome, cpf) values (2, 'Tafarel', '8168847903');

create table pessoa_juridicas (
    id serial not null primary key,
    pessoa_id integer not null references pessoas(id),
    razao_social varchar(100) not null,
    cnpj varchar(14) not null unique
);
create trigger limpa_cnpj before insert on pessoa_juridicas for each row execute procedure trigger_limpa_cnpj();
insert into pessoa_juridicas (pessoa_id, razao_social, cnpj) values (5, 'Universidade Comunitária da Região de Chapecó', '82804642000108');

create table telefones (
    id serial not null primary key,
    pessoa_id integer not null references pessoas(id),
    numero_com_ddd varchar(11) not null,
    eh_principal boolean default false not null,
    modificado_as timestamp without time zone not null,
    unique (pessoa_id, numero_com_ddd)
);
create trigger set_modificado_as before update on telefones for each row execute procedure trigger_set_modificado_as();

create table emails (
    id serial not null primary key,
    pessoa_id integer not null references pessoas(id),
    email varchar not null,
    eh_principal boolean default false not null,
    unique (pessoa_id, email)
);

create table entidades (
    id serial not null primary key,
    pessoa_id integer not null references pessoas(id)
);
insert into entidades (pessoa_id) values (3), (4);

create table usuarios (
    id serial not null primary key,
    pessoa_id integer not null references pessoas(id),
    login varchar(60) not null unique,
    senha varchar(128) not null,
    ultimo_acesso timestamp without time zone,
    ultima_mundaca_senha timestamp without time zone not null,
    criado_as timestamp without time zone not null,
    deletado_as timestamp without time zone
);
create trigger set_criado_as before insert on usuarios for each row execute procedure trigger_set_criado_as();

insert into usuarios (pessoa_id, login, senha, ultima_mundaca_senha) values
(1, 'root', '$2b$12$KyKaNFWx4L7UAW95bqZPCuwSpaBxslgsfJMDjylQtJq0SaoDBRPb2', now()),
(2, 'lucas@tafarel.com.br', '$2b$12$KyKaNFWx4L7UAW95bqZPCuwSpaBxslgsfJMDjylQtJq0SaoDBRPb2', now());

create table usuario_configuracoes (
    usuario_id integer not null references usuarios(id),
    chave varchar(30) not null,
    valor varchar(50) not null,
    primary key (usuario_id, chave)
);

create table usuario_entidades (
    usuario_id integer not null references usuarios(id),
    entidade_id integer not null references entidades(id),
    primary key (usuario_id, entidade_id)
);
insert into usuario_entidades (usuario_id, entidade_id) values (1, 1), (2, 2);

-- Financeiro
create table moedas (
    id serial not null primary key,
    nome varchar(20) not null,
    nome_plural varchar(20) not null,
    sigla varchar(5) not null
);
insert into moedas (nome, nome_plural, sigla) values ('Real', 'Reais', 'R$');

create table centro_custos (
    id serial not null primary key,
    entidade_id integer not null references entidades(id),
    centro_custo_id integer references centro_custos(id),
    nome varchar(50) not null,
    descricao varchar(255)
);

create table contas (
    id serial not null primary key,
    entidade_id integer not null references entidades(id),
    nome varchar(50) not null,
    deletado_as timestamp without time zone
);

create table bancos (
    id serial not null primary key,
    codigo integer not null unique,
    nome varchar(50) not null
);
insert into bancos (codigo, nome) values
(001, 'Banco do Brasil'),
(104, 'Caixa Econômica Federal'),
(237, 'Banco Bradesco'),
(341, 'Itaú Unibanco'),
(033, 'Banco Santander'),
(422, 'Banco Safra'),
(077, 'Banco Inter'),
(197, 'Banco Stone');

create table agencias (
    id serial not null primary key,
    banco_id integer not null references bancos(id),
    codigo integer not null,
    digito integer not null,
    unique(banco_id, codigo)
);

create table conta_bancarias (
    id serial not null primary key,
    entidade_id integer not null references entidades(id),
    conta_id integer not null references contas(id),
    agencia_id integer not null references agencias(id),
    numero integer not null,
    digito integer not null,
    deletado_as timestamp without time zone
);

create table duplicatas (
    id serial not null primary key,
    centro_custo_id integer not null references centro_custos(id),
    entidade_id integer not null references entidades(id),
    conta_id integer not null references contas(id),
    moeda_id integer not null references moedas(id),
    pessoa_id integer not null references pessoas(id),
    usuario_id integer not null references usuarios(id),
    numero_parcelas smallint not null,
    numero_parcelas_abertas smallint not null,
    valor_cobrado numeric(10, 2) not null,
    valor_pago numeric(10, 2) not null,
    valor_multa numeric(5, 2) not null,
    valor_juros numeric(5, 2) not null,
    valor_desconto numeric(8, 2) not null,
    valor_aberto numeric(10, 2) not null,
    status char(1) not null check (status in ('A', 'F', 'E')),
    sinal smallint not null,
    data_lancamento date not null,
    data_ultimo_pagamento date,
    criado_as timestamp without time zone not null
);
create trigger set_criado_as before insert on duplicatas for each row execute procedure trigger_set_criado_as();

create table duplicata_parcelas (
    id serial not null primary key,
    duplicata_id integer not null references duplicatas(id),
    data_vencimento date not null,
    numero_parcela smallint not null,
    valor_cobrado numeric(10, 2) not null,
    valor_pago numeric(10, 2) not null,
    valor_multa numeric(5, 2) not null,
    valor_juros numeric(5, 2) not null,
    valor_desconto numeric(8, 2) not null,
    valor_aberto numeric(10, 2) not null,
    status char(1) not null check (status in ('A', 'F', 'E')),
    data_ultimo_pagamento date,
    criado_as timestamp without time zone not null
);
create trigger set_criado_as before insert on duplicata_parcelas for each row execute procedure trigger_set_criado_as();

create table duplicata_parcela_hists (
    id serial not null primary key,
    duplicata_parcela_id integer not null references duplicata_parcelas(id),
    usuario_id integer not null references usuarios(id),
    valor numeric(10, 2) not null,
    valor_multa numeric(5, 2) not null,
    valor_juros numeric(5, 2) not null,
    valor_desconto numeric(8, 2) not null,
    tipo_lancamento char(1) not null,
    detalhes text,
    data_movimento date not null,
    criado_as timestamp without time zone not null
);
create trigger set_criado_as before insert on duplicata_parcela_hists for each row execute procedure trigger_set_criado_as();

-- Controle de Produtos / Estoque
create table produtos (
    id serial not null primary key,
    tipo_id integer not null references tipos(id),
    unidade_medida_id integer not null references tipos(id),
    nome varchar(100) not null,
    descricao varchar
);
/*insert into produtos (tipo_id, unidade_medida_id, nome) values
-- Adubo
(2, 25, 'Nitrato de amônio'),
(2, 25, 'Sulfato de amônio'),
(2, 25, 'Superfosfato simples'),
(2, 25, 'Superfosfato triplo'),
(2, 25, 'Ureia'),
(2, 25, 'Cloreto de potássio'),
(2, 25, 'Sulfato de potássio'),
(2, 25, 'Sulfato de magnésio'),
(2, 25, 'Fosfato diamônico'),
(2, 25, 'Calcário agrícola'),
(2, 25, 'Nitrogênio líquido'),
(2, 25, 'Fertilizante orgânico'),
(2, 25, 'Farinha de ossos'),
(2, 25, 'Torta de mamona'),
(2, 25, 'Estrume de gado'),
(2, 25, 'Composto orgânico'),
(2, 25, 'Vermicomposto'),
(2, 25, 'Fosfato natural'),
(2, 25, 'Sulfato de zinco'),
(2, 25, 'Sulfato de ferro'),
(2, 25, 'Sulfato de cobre'),
(2, 25, 'Sulfato de manganês'),
(2, 25, 'Ácido bórico'),
(2, 25, 'Ácido muriático'),
-- Inseticida
(3, 25, 'Deltametrina'),
(3, 25, 'Imidacloprido'),
(3, 25, 'Clorpirifós'),
(3, 25, 'Malatião'),
(3, 25, 'Cipermetrina'),
(3, 25, 'Fipronil'),
(3, 25, 'Permetrina'),
(3, 25, 'Bifentrina'),
(3, 25, 'Piriproxifeno'),
(3, 25, 'Acefato'),
(3, 25, 'Diclorvós'),
(3, 25, 'Propoxur'),
(3, 25, 'Acetamiprid'),
(3, 25, 'Etofenprox'),
(3, 25, 'Lambda cialotrina'),
(3, 25, 'Abamectina'),
(3, 25, 'Piretrina'),
(3, 25, 'Metomil'),
(3, 25, 'Tiametoxam'),
(3, 25, 'Spinosad'),
(3, 25, 'Nitenpyram'),
(3, 25, 'Fenoxycarb'),
(3, 25, 'Pirazol'),
(3, 25, 'Neonicotinoides'),
(3, 25, 'Organofosforados'),
(3, 25, 'Piretróides'),
(3, 25, 'Carbamatos'),
-- Sementes
(4, 25, 'Milho'),
(4, 25, 'Trigo'),
(4, 25, 'Arroz'),
(4, 25, 'Soja'),
(4, 25, 'Algodão'),
(4, 25, 'Cana de açúcar'),
(4, 25, 'Feijão'),
(4, 25, 'Café'),
(4, 25, 'Sorgo'),
(4, 25, 'Aveia'),
(4, 25, 'Batata'),
(4, 25, 'Cevada'),
(4, 25, 'Girassol'),
(4, 25, 'Tomate'),
(4, 25, 'Maçã'),
(4, 25, 'Banana'),
(4, 25, 'Uva'),
(4, 25, 'Canola'),
(4, 25, 'Amendoim'),
(4, 25, 'Alface'),
(4, 25, 'Beterraba'),
(4, 25, 'Cenoura'),
(4, 25, 'Cebola'),
(4, 25, 'Melancia'),
(4, 25, 'Abóbora'),
(4, 25, 'Pimentão'),
(4, 25, 'Pepino'),
(4, 25, 'Melão'),
(4, 25, 'Espinafre'),
(4, 25, 'Pêssego'),
(4, 25, 'Pera'),
(4, 25, 'Morango'),
(4, 25, 'Abacaxi'),
(4, 25, 'Mamão'),
(4, 25, 'Aipo'),
(4, 25, 'Repolho'),
(4, 25, 'Brócolis'),
(4, 25, 'Couve flor'),
(4, 25, 'Abóbora'),
(4, 25, 'Açaí'),
(4, 25, 'Kiwi'),
(4, 25, 'Manga'),
(4, 25, 'Laranja'),
(4, 25, 'Limão'),
(4, 25, 'Tangerina'),
(4, 25, 'Milho doce'),
(4, 25, 'Feijão verde'),
(4, 25, 'Ervilha'),
(4, 25, 'Feijão de lima'),
(4, 25, 'Feijão mungo'),
-- Fungicidas
(5, 25, 'Mancozebe'),
(5, 25, 'Tiofanato metílico'),
(5, 25, 'Tebuconazol'),
(5, 25, 'Propiconazol'),
(5, 25, 'Clorotalonil'),
(5, 25, 'Difenoconazol'),
(5, 25, 'Azoxistrobina'),
(5, 25, 'Piraclostrobina'),
(5, 25, 'Cletodim'),
(5, 25, 'Metiram'),
(5, 25, 'Ciproconazol'),
(5, 25, 'Epoxiconazol'),
(5, 25, 'Carbendazim'),
(5, 25, 'Benomil'),
(5, 25, 'Flutriafol'),
(5, 25, 'Trifloxistrobina'),
(5, 25, 'Pyraclostrobina'),
(5, 25, 'Fludioxonil'),
(5, 25, 'Ditiocarbamatos'),
(5, 25, 'Folpete'),
(5, 25, 'Captana'),
(5, 25, 'Tebufenozida'),
(5, 25, 'Triadimenol'),
(5, 25, 'Metconazol'),
(5, 25, 'Tebucanozol'),
(5, 25, 'Oxistrobina'),
(5, 25, 'Fosetil Al'),
(5, 25, 'Iprodiona'),
(5, 25, 'Cianazina'),
(5, 25, 'Metalaxil'),
(5, 25, 'Metrafenona'),
(5, 25, 'Azimsulfurona'),
(5, 25, 'Fipronil'),
(5, 25, 'Dimetomorfo'),
(5, 25, 'Fluazinam'),
(5, 25, 'Fenhexamid'),
(5, 25, 'Triflumizol'),
(5, 25, 'Tebufenoquim'),
(5, 25, 'Flumioxazin'),
(5, 25, 'Kresoxim metil'),
(5, 25, 'Bentazona'),
(5, 25, 'Isofenfos'),
(5, 25, 'Thiram'),
(5, 25, 'Tebupirimfos'),
(5, 25, 'Mepiquat'),
(5, 25, 'Pirimor'),
(5, 25, 'Tebucanozol'),
(5, 25, 'Procloraz'),
(5, 25, 'Iprovalicarbe'),
(5, 25, 'Flutriafol'),
--
(6, 25, 'Glyphosate'),
(6, 25, '2,4-D'),
(6, 25, 'Atrazine'),
(6, 25, 'Paraquat'),
(6, 25, 'Clethodim'),
(6, 25, 'Imazapyr'),
(6, 25, 'Metribuzin'),
(6, 25, 'Diuron'),
(6, 25, 'Picloram'),
(6, 25, 'Pendimethalin'),
(6, 25, 'S-metolachlor'),
(6, 25, 'Flumioxazin'),
(6, 25, 'Sulfentrazone'),
(6, 25, 'Metolachlor'),
(6, 25, 'Oxyfluorfen'),
(6, 25, 'Clopyralid'),
(6, 25, 'Dicamba'),
(6, 25, 'Glufosinate'),
(6, 25, 'Haloxyfop'),
(6, 25, 'Quinclorac'),
(6, 25, 'Bentazone'),
(6, 25, 'Sethoxydim'),
(6, 25, 'Butachlor'),
(6, 25, 'Linuron'),
(6, 25, 'Isoproturon'),
(6, 25, 'Mesotrione'),
(6, 25, 'Cyanazine'),
(6, 25, 'Bromoxynil'),
(6, 25, 'Nicosulfuron'),
(6, 25, 'Triclopyr'),
(6, 25, 'Tebuthiuron'),
(6, 25, '2,4-DB'),
(6, 25, 'Fomesafen'),
(6, 25, 'Propanil'),
(6, 25, 'Fluroxypyr'),
(6, 25, 'Indaziflam'),
(6, 25, 'Acetochlor'),
(6, 25, 'Clomazone'),
(6, 25, 'Flazasulfuron'),
(6, 25, 'Glufosinate'),
(6, 25, 'Glucopenciquato'),
(6, 25, 'Metolachlor'),
(6, 25, 'Bentazone'),
(6, 25, 'Pinoxaden'),
(6, 25, 'Tepraloxydim'),
(6, 25, 'Picolinafen'),
(6, 25, 'Fluthiacet-methyl'),
(6, 25, 'Metsulfuron-methyl'),
(6, 25, 'Haloxyfop-methyl'),
(6, 25, 'Linuron');*/

create table estoques (
    id serial not null primary key,
    entidade_id integer not null references entidades(id),
    nome varchar(100) not null
);

create table duplicata_detalhes (
    id serial not null primary key,
    duplicata_id integer not null references duplicatas(id),
    produto_id integer not null references produtos(id)
);

create table estoque_produtos (
    id serial not null primary key,
    duplicata_detalhe_id integer references duplicata_detalhes(id),
    estoque_id integer not null references estoques(id),
    produto_id integer not null references produtos(id),
    quantidade numeric(8, 2) not null,
    data date not null,
    sinal smallint not null,
    lancamento_manual boolean not null,
    criado_as timestamp without time zone not null
);
create trigger set_criado_as before insert on estoque_produtos for each row execute procedure trigger_set_criado_as();
comment on column estoque_produtos.quantidade is 'A quantidade é sempre dada em (KG, L e M)';

-- Clientes e Fornecedores
create table cliente_fornecedores (
    id serial not null primary key,
    pessoa_id integer not null references pessoas(id),
    inscricao_estadual varchar(20),
    inscricao_municipal varchar(20)
);
insert into cliente_fornecedores (pessoa_id) values (5);

create table fazendas (
    id serial not null primary key,
    responsavel_id integer not null references pessoas(id),
    nome varchar(100) not null
);

create table safras (
    id serial not null primary key,
    entidade_id integer not null references entidades(id),
    periodo_agricola_id integer not null references tipos(id),
    sistema_manejo_id integer not null references tipos(id),
    fazenda_id integer not null references fazendas(id),
    centro_custo_id integer not null references centro_custos(id),
    produto_plantado_id integer not null references produtos(id),
    talhao varchar(50) not null,
    area_he numeric(8, 2) not null,
    data_plantio date,
    data_colheita date,
    peso_colhido numeric(9, 2)
);
comment on column safras.peso_colhido is 'O peso é sempre dado em KG';

create table safra_uso_produtos (
    id serial not null primary key,
    safra_id integer not null references safras(id),
    pratica_agricola_id integer not null references tipos(id),
    lancamento_baixa_estoque_id integer not null references estoque_produtos(id) unique,
    descricao text
);

create table produto_valores (
    id serial not null primary key,
    usuario_id integer not null references usuarios(id),
    produto_id integer not null references produtos(id),
    cliente_fornecedor_id integer references cliente_fornecedores(id),
    valor numeric(10, 2) not null,
    data date not null
);
comment on column produto_valores.valor is 'O valor é sempre dado para 1 (KG ou L)';

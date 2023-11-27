insert into produtos (tipo_id, unidade_medida_id, nome)
select
	-- Número de 2 a 6
	round(random() * 4) + 2 as tipo_id,
	-- Número 24 ou 25
	round(random() * 1) + 24 as unidade_medida_id,
	'Produto #' || row_number() over () as nome
from
	generate_series(1, 5000)
;


insert into produto_valores (usuario_id, produto_id, cliente_fornecedor_id, valor, data)
select
	1 as usuario_id,
	produtos.id as produto_id,
	1 as cliente_fornecedor_id,
	-- Valor entre 60 e 75 (duas casas decimais)
	round((random() * (75 - 60) + 60)::numeric, 2) as valor,
	-- Data começando hoje e vai descendo de 1 a 1 dias por vez
	(current_date - (row_number() over ()) * (round(random()) + 1) * '1 day'::interval)::date as data
from
	produtos, generate_series(1, 100)
;


insert into fazendas (responsavel_id, nome) values (1, 'Fazendinha :)');
insert into centro_custos (entidade_id, nome) values (1, 'Geral');


insert into safras (entidade_id, periodo_agricola_id, sistema_manejo_id, produto_plantado_id, fazenda_id, centro_custo_id, talhao, area_he, data_plantio, peso_colhido)
select
	1 as entidade_id,
	pa.id as periodo_agricola_id,
	sm.id as sistema_manejo_id,
	p.id as produto_plantado_id,
	1 as fazenda_id,
	1 as centro_custo_id,
	'Talhão #' || row_number() over () as talhao,
	-- Valor entre 100 e 200 (duas casas decimais)
	round((random() * (200 - 100) + 100)::numeric, 2) as area_he,
	-- Data começando hoje e vai descendo de 1 a 1 dias por vez
	(current_date - (row_number() over ()) * (round(random()) + 1) * '1 day'::interval)::date as data_plantio,
	-- Valor entre 5000 e 10000 (duas casas decimais)
	round((random() * (10000 - 5000) + 5000)::numeric, 2) as peso_colhido
from
	tipos sm, tipos pa, (
		select *
		from produtos
		where tipo_id = 4  -- Semente
		limit 10
	) p, generate_series(1, 20)
where
	sm.tipo = 'SISTEMA_MANEJO'
	and sm.nome = 'Convencional'
	and pa.tipo = 'PERIODO_AGRICOLA'
	and pa.nome = 'Plantio de Primavera'
;


insert into estoques (entidade_id, nome) values (1, 'Geral');


with baixa_estoque_ids as (
	insert into estoque_produtos (estoque_id, produto_id, quantidade, data, sinal, lancamento_manual, criado_as)
	select
		1 as estoque_id,
		p.id as produto_id,
		-- Valor entre 100 e 250 (duas casas decimais)
		round((random() * (250 - 100) + 100)::numeric, 2) as quantidade,
		-- Data começando hoje e vai descendo de 1 a 1 dias por vez
		-- (current_date - (row_number() over ()) * (round(random()) + 1) * '1 day'::interval)::date as data,
		'2000-01-01' as data,
		1 as sinal,
		false as lancamento_manual,
		'2000-01-01 00:00:00'::timestamp as criado_as
	from
		produtos p, generate_series(1, 500)
	where
		p.tipo_id != 4  -- Não é semente
	returning id
)
insert into safra_uso_produtos (safra_id, pratica_agricola_id, lancamento_baixa_estoque_id)
select
	round((random() * ((select max(id) from safras) - 1) + 1)::numeric) as safra_id,
	pa.id as pratica_agricola_id,
	le.id as lancamento_baixa_estoque_id
from
	tipos pa, baixa_estoque_ids le
where
	pa.tipo = 'PRATICAS_AGRICOLAS'
	and pa.nome = 'TS'
;
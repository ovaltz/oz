-- Problema 3: arquivos validados (tipo, tamanho, nome, caminho) e com as mesmas regras de acesso do job.
begin;
select teste.semear();

select teste.como('criacao_a');
insert into arquivos (job_id, pasta, tipo, nome, mime, tamanho_bytes, caminho_storage)
  values (teste.job('a1'), 'previas', 'imagem', 'kv-v1.png', 'image/png', 500000,
          teste.ag('a') || '/' || teste.job('a1') || '/abc123.png');
select teste.ok((select enviado_por from arquivos where nome = 'kv-v1.png') = teste.u('criacao_a'),
  'Criação sobe prévia no próprio job e fica registrado quem enviou');

select teste.erro(format($$insert into arquivos (job_id, pasta, tipo, nome, mime, tamanho_bytes, caminho_storage)
  values (%L, 'previas', 'imagem', 'x.svg', 'image/svg+xml', 1000, %L)$$,
  teste.job('a1'), teste.ag('a') || '/' || teste.job('a1') || '/x.svg'), 'arquivos_check', 'SVG é recusado (pode esconder código)');
select teste.erro(format($$insert into arquivos (job_id, pasta, tipo, nome, mime, tamanho_bytes, caminho_storage)
  values (%L, 'previas', 'imagem', 'grande.png', 'image/png', 50000000, %L)$$,
  teste.job('a1'), teste.ag('a') || '/' || teste.job('a1') || '/grande.png'), 'arquivos_check', 'imagem acima de 10 MB vai para o Drive, não para o app');
select teste.erro(format($$insert into arquivos (job_id, pasta, tipo, nome, mime, tamanho_bytes, caminho_storage)
  values (%L, 'previas', 'imagem', '../../segredo.png', 'image/png', 1000, %L)$$,
  teste.job('a1'), teste.ag('a') || '/' || teste.job('a1') || '/a.png'), 'arquivos_nome_check', 'nome com "../" é recusado');
select teste.erro(format($$insert into arquivos (job_id, pasta, tipo, nome, mime, tamanho_bytes, caminho_storage)
  values (%L, 'previas', 'imagem', 'a.png', 'image/png', 1000, %L)$$,
  teste.job('a1'), teste.ag('b') || '/' || teste.job('b1') || '/a.png'), 'fora da pasta', 'arquivo não pode apontar para a pasta de outra agência');
select teste.erro(format($$insert into arquivos (job_id, pasta, tipo, nome, url)
  values (%L, 'referencias', 'link', 'ref', 'http://site.com')$$, teste.job('a1')), 'arquivos_check', 'link sem https é recusado');
select teste.erro(format($$insert into arquivos (job_id, pasta, tipo, nome, url)
  values (%L, 'referencias', 'link', 'ref', 'javascript:alert(1)')$$, teste.job('a1')), 'arquivos_check', 'link com código é recusado');
insert into arquivos (job_id, pasta, tipo, nome, url) values (teste.job('a1'), 'referencias', 'link', 'Pinterest', 'https://pin.it/abc');
insert into arquivos (job_id, pasta, tipo, nome, drive_file_id, final)
  values (teste.job('a1'), 'entregas', 'drive', 'KV final.psd', '1AbCdEfGhIjKlMnOp', true);
select teste.ok((select count(*) from arquivos) = 3, 'link https e arquivo final do Drive entram');

select teste.erro(format($$insert into arquivos (job_id, pasta, tipo, nome, url)
  values (%L, 'referencias', 'link', 'ref', 'https://a.com')$$, teste.job('a2')), 'row-level security', 'Criação não sobe arquivo em job alheio');
select teste.erro(format($$insert into arquivos (job_id, pasta, tipo, nome, url)
  values (%L, 'orcamentos', 'link', 'orc', 'https://a.com')$$, teste.job('a1')), 'row-level security', 'Criação não mexe na pasta de orçamentos');
select teste.erro($$update arquivos set caminho_storage = 'outro' where nome = 'kv-v1.png'$$,
  'permission denied', 'arquivo enviado não troca de conteúdo; vira nova versão');
reset role;

insert into arquivos (job_id, pasta, tipo, nome, mime, tamanho_bytes, caminho_storage)
  values (teste.job('a1'), 'orcamentos', 'pdf', 'ORC-0001-0001.pdf', 'application/pdf', 80000,
          teste.ag('a') || '/' || teste.job('a1') || '/orc1.pdf');
select teste.como('criacao_a');
select teste.ok(not exists (select 1 from arquivos where pasta = 'orcamentos'), 'Criação não vê o PDF do orçamento');
select teste.como('criacao2_a');
select teste.ok((select count(*) from arquivos) = 0, 'quem não está no job não vê os arquivos dele');
select teste.como('atendimento_a');
select teste.ok((select count(*) from arquivos) = 4, 'Atendimento vê todos os arquivos, inclusive orçamento');
rollback;

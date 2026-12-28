# Perfil normativo de Moçambique — 2026-12-28

## Política
Prioridade ao Boletim da República, ministérios, ARENE, INNOQ, OrdEM, LEM, entidades de água, município e gestor da rede. Não confundir regulamento nacional, NM, referência de projecto estrangeira e critério do motor. As fontes constam de normas/mz/catalogo.json. Consulta de sumário comprova título e revogação expressa, não cada artigo nem vigência consolidada. As fontes secundárias REGEU e REBAP precisam de confronto com edição autêntica. Não reproduzimos normas técnicas protegidas.

## Correcções materiais
D98/2024 revoga D30/2003; Lei 9/2024 rege serviço público. D15/2004 é referência predial separada; não se assume que D98 revoga D15. Removida atribuição da dotação de 125 L/pessoa/dia ao diploma revogado; manter hipótese explícita. Cenário de pressão estimado não é dado de entidade gestora. Lei eléctrica 12/2022 revoga 21/97; D60/2021 licenciamento; D51/2013 competência. D67/2011 é de distribuição BT. RTIEBT e NBR continuam como referências estrangeiras do cálculo legado, sem declaração de vigência MZ.
RSA/REBAP são diplomas portugueses utilizados em projectos moçambicanos; não foi localizada prova de adopção nacional geral. Eurocódigo mantém família independente, sem parâmetros nacionais comprovados.

## Regras computacionais
- REGEU arts. 27–30 e 31: dimensões correntes; vãos nominais apenas proxy, excepções não automatizadas; pé-direito real, ventilação, vizinhos e demais regras pendentes.
- REBAP art. 105.1: espaçamento de armadura inferior da laje <= min(1,5h; 0,35m); art. 78.2: recobrimento B25 para pilares, considerando agressividade presumida e diâmetro de varão. Apenas família RSA/REBAP. Não verificar 105.2 ou restante REBAP como concluído.
- D15 art. 13(2): pressão nos consumidores com caudal positivo 50–600 kPa; 150–300 kPa recomendação (não erro obrigatório). Art. 23(1)b: velocidade 0,5–2,0 m/s. Art. 20: dados entidade gestora pendentes. Comando engenharia agua-mz com modelo de árvore hidráulica e caudais impostos.
- D15 arts. 90, 110, 154, 155: separação declarada (não inferida), inclinação conforme classe de ramal, DN125 apenas para ramal de ligação pública. Comando normas-mz saneamento. Não calcula escoamento de drenagem.
- Electricidade: critério técnico legado Ib <= In <= Iz, NÃO regra legal MZ demonstrada. Não certifica protecções ou símbolos.
- Cada entrega: Normas_MZ.json/CSV e Catalogo_normativo_MZ.json, SHA256 pelo manifesto da entrega. Sem aprovação normativa; verificações parciais, pendências expressas. O motor legado continua a rejeitar alguns casos de excepção REGEU, sem tentar relaxá-los.

## Simbologia
D15 arts. 3 e 87: NM primeiro, depois anexos 1/2 e 11/12 na ausência da NM; SI. Art. 250 carimbo, 251 unidades. NM 39 (eléctrica), NM 66/67 (segurança) e NM 352/353, NM 231 identificadas mas não reproduzidas nem certificadas. Obter texto e edição actual via INNOQ; não declarar as figuras antigas conformes. Para estruturas, REBAP art. 6 e anexo III, SI, não declarar o perfil internacional como NM.

## Pendente
Texto integral D98/2024, restantes artigos técnicos de incêndios D23/2024 e acessibilidade actual; fontes INNOQ licenciadas; regras prediais eléctricas específicas (siglas RSIUEE/RSICEE sem adopção local confirmada); manual EDM; parâmetros sísmicos, ciclónicos e geotécnicos locais; posturas e planos municipais; dimensionamento completo, testes de engenharia e validação por técnicos habilitados. A compilação verifica software, não conformidade legal ou segurança de construção.

## Segurança e execução eléctrica
D23/2024 arts. 20–21: verificação parcial de largura, altura livre, raios, declive e cargas das vias de socorro, diferenciando alturas até 9 m e superiores, impasses e dados ausentes. Arts. 114–117: placas salientes e espaçamento, com excepções de âmbito. Comando `planta normas-mz incendio exemplos/incendio_mz.json resultado.json`. Não classifica automaticamente a categoria de risco nem aprova excepções. D51/2013 arts. 22–24: lista de ensaios e documentação obrigatórios a comprovar em obra; não inventa medições nem autentica técnicos. Estimativas de vãos e recomendações são contadas à parte.

## Complemento local, sem substituir outras famílias
`contexto_mz` é opcional no JSON do projecto e não altera o cálculo estrutural existente. Compara recuos parametrizados, pressão de vento e tensão admissível efectivamente usadas com dados locais declarados e respectiva referência. Sem autenticação automática. `planta normas-mz contexto MODELO.json RESULTADO.json` verifica dados explícitos de acessibilidade pública (D53/2008 arts. 5, 7–9, 17, revisão necessária à luz D20/2026), colectores públicos (D98/2024 arts. 116,118, reprodução secundária, apenas estimativas), parecer eléctrico (D31/2026 art. 73) e zoneamento escolar (DM122/2021 arts. 8–10, apenas escolas). Os exemplos são sintéticos, não requisitos de município real. As verificações de acessibilidade não abrangem o percurso integral. As fontes INNOQ, edição oficial integral D98 e D20, licenciamento municipal, parâmetros locais, restantes artigos e simbologia integral continuam por confirmar. Mantém todos os perfis anteriores. Não presume valores nacionais universais nem aprovação profissional.

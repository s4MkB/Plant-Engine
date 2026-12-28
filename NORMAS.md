# Normas do motor

Regra: cada projecto escolhe UMA família. Não se misturam coeficientes entre famílias.

## Implementado (pré-dimensionamento, por validar por engenheiro)
| Perfil (`estrutura.norma`) | Conteúdo | Limites |
|---|---|---|
| `rsa-rebap` (por defeito) | RSA e REBAP, B25/A400 | esforço transverso, punçoamento, flecha, fendas e amarração conferidos em cópia não oficial (quadros em imagem não lidos; texto das fendas pouco legível) |
| `eurocodigo` | EN 1990/1991/1992-1-1 de 1.ª geração, C25/30, B500 | valores recomendados, sem Anexos Nacionais; sem EC7 e EC8 |

Arquitectura: só o REGEU de Moçambique (1960), lido em cópia não oficial.

## Por acrescentar, pela ordem proposta
1. ACI 318 + ASCE 7 (Américas)
2. NBR 6118, 6120, 6122, 6123 (Brasil)
3. SANS 10160 e 10100 (África do Sul); confirmar país a país o resto de África
4. Anexos Nacionais, EC8 (sismo), EC7 (geotecnia) e 2.ª geração dos Eurocódigos
5. Regulamentos de arquitectura por país

## Como acrescentar um perfil
Novo perfil em `src/normas.rs`, um teste calculado à mão, texto oficial consultado e registo nesta tabela.

## Comum a todos, ainda simplificado
Força sísmica e de vento por coeficiente assumido (`coef_sismico`, `vento_kpa` permitem impor valores; as zonas por defeito são as de Moçambique),
solo por tensão admissível, lajes maciças por faixas, vigas isostáticas, flecha pelo método do EC2 em ambos os perfis.

## Solo, sismo e vento por região
Não há mapa de tensão admissível: os mapas de solos são agronómicos. `estrutura.solo` dá valores indicativos, a confirmar por ensaio.
Sismo: o mapa mundial GEM é CC BY-NC-SA (uso comercial exige licença).

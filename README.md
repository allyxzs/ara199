<p align="center">
  <img src="assets/demo.gif" width="820" alt="ARA 199 Central Suprema de Fundamentos em ação">
</p>

<p align="center">
  <img src="assets/logo.svg" width="96" alt="Logo do ARA 199 Central Suprema de Fundamentos">
</p>

# ARA 199 · Central Suprema de Fundamentos

**Catálogo e hub da família ARA 1xx — 99 agentes de fundamentos e aprendizado num lugar só.**

O ARA 199 fecha a família **1xx Fundamentos & Aprendizado** como sua central: cataloga os **99 agentes de 100 a 198** (nome e slogan reais, extraídos dos README de cada um), organiza em **8 faixas temáticas** — Computação & Web, Matemática/Leitura/Estudo, Ciência & Sociedade, Direitos & Saúde, Artes/Línguas/Acessibilidade, Trabalho & Vida Prática, Negócios/Casa/Cozinha e Mão na Massa & Futuro — e busca por termo (sem precisar de acento), faixa ou número. Rust sem crates externas, só na sua máquina.

![Interface do ARA 199](assets/print.png)

## O que ele faz

- **Catálogo real 100–198** — nome e slogan de cada agente, sem buraco na sequência (teste garante).
- **Busca amigável** — "logica" acha Lógica Básica; "137" acha Física do Cotidiano; faixa também busca.
- **Contagem por faixa** — a demo e o gráfico mostram como a família se distribui pelos temas.
- **Hub dourado/roxo premium** — grade de cartões com busca e pílulas de faixa, número em gradiente.
- **Porta de cada agente** — cada cartão mostra o `127.0.0.1:NNN0` onde o agente irmão roda.

## Demo (saída real, determinística)

```text
ARA 199 — Central Suprema de Fundamentos (demo determinística, 2026-12-16)
Catálogo da família ARA 1xx: 99 agentes (100–198)
  Computação & Web: 20 agentes
  Matemática, Leitura & Estudo: 16 agentes
  Ciência & Sociedade: 10 agentes
  Direitos & Saúde: 5 agentes
  Artes, Línguas & Acessibilidade: 10 agentes
  Trabalho & Vida Prática: 13 agentes
  Negócios, Casa & Cozinha: 6 agentes
  Mão na Massa & Futuro: 19 agentes

Busca de exemplo por 'logica':
  100 Lógica Básica — Raciocínio lógico passo a passo para iniciantes: monte a tabela-verdade clicando nas células.
  189 Meio Ambiente Essencial — Ecossistemas, reciclagem e pegada ecológica no dia a dia.
  192 Jogos de Lógica — Sudoku, enigmas e raciocínio dedutivo para treinar a mente.

Primeiro e último do catálogo:
  100 Lógica Básica (porta 1000)
  198 Carreira em Tecnologia (porta 1980)
```

![Gráfico do ARA 199](assets/grafico.svg)

## Como rodar

```bash
./bin/ara199 demo
./bin/ara199 buscar saude
./bin/ara199 catalogo exemplo/busca.json
./bin/ara199 serve
```

Depois abra `http://127.0.0.1:1990` — só nesta máquina.

## API local

- `GET /api/health` → `{"ok":true,"agente":"ara199","porta":1990}`
- `GET /api/demo` → total, contagem por faixa, catálogo completo e busca de exemplo
- `GET /api/catalogo` → os 99 agentes
- `POST /api/buscar` → `{"termo":"logica"}` devolve os resultados


## Testes

```bash
make check   # testes + gráfico determinístico (diff) + demo + exemplo
```

## Privacidade

Local e privado: servidor só em `127.0.0.1:1990`, sem rede externa, sem CDN,
sem telemetria e zero dependências — só a biblioteca padrão. Nenhum dado sai
da sua máquina.

## Licença

MIT © 2026 allyxzs. Família ARA 1xx — Fundamentos & Aprendizado.

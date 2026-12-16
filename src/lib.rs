//! ARA 199 — Central Suprema de Fundamentos
//! Catálogo e hub da família ARA 1xx (100–198): listar, buscar por
//! termo/faixa e contar por faixa temática. Sem crates externas.

pub mod catalogo;
pub mod pagina;

use catalogo::{Agente, CATALOGO};

pub const FAIXAS: &[(u16, u16, &str)] = &[
    (100, 119, "Computação & Web"),
    (120, 135, "Matemática, Leitura & Estudo"),
    (136, 145, "Ciência & Sociedade"),
    (146, 150, "Direitos & Saúde"),
    (151, 160, "Artes, Línguas & Acessibilidade"),
    (161, 173, "Trabalho & Vida Prática"),
    (174, 179, "Negócios, Casa & Cozinha"),
    (180, 198, "Mão na Massa & Futuro"),
];

pub fn faixa_de(numero: u16) -> &'static str {
    for (ini, fim, nome) in FAIXAS {
        if numero >= *ini && numero <= *fim {
            return nome;
        }
    }
    "Central"
}

/// Remove acentos comuns e baixa a caixa, para busca amigável.
pub fn normalizar(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' | 'Á' | 'À' | 'Â' | 'Ã' => 'a',
            'é' | 'è' | 'ê' | 'ë' | 'É' | 'Ê' => 'e',
            'í' | 'ì' | 'î' | 'Í' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' | 'Ó' | 'Ô' | 'Õ' => 'o',
            'ú' | 'ù' | 'û' | 'ü' | 'Ú' => 'u',
            'ç' | 'Ç' => 'c',
            'ñ' | 'Ñ' => 'n',
            outro => outro.to_ascii_lowercase(),
        })
        .collect()
}

pub fn buscar(termo: &str) -> Vec<&'static Agente> {
    let t = normalizar(termo.trim());
    if t.is_empty() {
        return CATALOGO.iter().collect();
    }
    CATALOGO
        .iter()
        .filter(|a| {
            normalizar(a.nome).contains(&t)
                || normalizar(a.slogan).contains(&t)
                || a.numero.to_string() == t
                || normalizar(faixa_de(a.numero)).contains(&t)
        })
        .collect()
}

pub fn contagem_por_faixa() -> Vec<(&'static str, usize)> {
    FAIXAS
        .iter()
        .map(|(ini, fim, nome)| {
            (
                *nome,
                CATALOGO
                    .iter()
                    .filter(|a| a.numero >= *ini && a.numero <= *fim)
                    .count(),
            )
        })
        .collect()
}

pub fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

pub fn agente_json(a: &Agente) -> String {
    format!(
        "{{\"numero\":{},\"nome\":\"{}\",\"slogan\":\"{}\",\"faixa\":\"{}\",\"porta\":{}}}",
        a.numero,
        esc(a.nome),
        esc(a.slogan),
        esc(faixa_de(a.numero)),
        a.numero as u32 * 10
    )
}

pub fn lista_json(agentes: &[&Agente]) -> String {
    let itens: Vec<String> = agentes.iter().map(|a| agente_json(a)).collect();
    format!("[{}]", itens.join(","))
}

pub fn demo_json() -> String {
    let faixas: Vec<String> = contagem_por_faixa()
        .iter()
        .map(|(nome, q)| format!("{{\"faixa\":\"{}\",\"quantidade\":{}}}", esc(nome), q))
        .collect();
    format!(
        "{{\"agente\":\"ara199\",\"data_referencia\":\"2026-12-16\",\"total\":{},\"faixas\":[{}],\"catalogo\":{},\"exemplo_busca_termo\":\"logica\",\"exemplo_busca\":{}}}",
        CATALOGO.len(),
        faixas.join(","),
        lista_json(&CATALOGO.iter().collect::<Vec<_>>()),
        lista_json(&buscar("logica"))
    )
}

pub fn grafico_svg() -> String {
    let contagens = contagem_por_faixa();
    let max = contagens.iter().map(|(_, q)| *q).max().unwrap_or(1) as f64;
    let mut barras = String::new();
    for (i, (nome, q)) in contagens.iter().enumerate() {
        let alt = *q as f64 / max * 200.0;
        let x = 70 + i * 84;
        let cor = if i % 2 == 0 { "#d4a017" } else { "#8b5cf6" };
        let rotulo_curto = nome.split(' ').next().unwrap_or(nome);
        barras.push_str(&format!(
            "<rect x=\"{x}\" y=\"{:.1}\" width=\"56\" height=\"{alt:.1}\" rx=\"8\" fill=\"{cor}\"/><text x=\"{}\" y=\"{:.1}\" fill=\"#f5eeda\" font-size=\"16\" text-anchor=\"middle\">{q}</text><text x=\"{}\" y=\"330\" fill=\"#b8a888\" font-size=\"12\" text-anchor=\"middle\">{rotulo_curto}</text>",
            300.0 - alt,
            x + 28,
            288.0 - alt,
            x + 28
        ));
    }
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="760" height="380" viewBox="0 0 760 380">
<rect width="760" height="380" rx="18" fill="#171126"/>
<text x="40" y="48" fill="#faf3e0" font-family="sans-serif" font-size="22" font-weight="bold">Família ARA 1xx: agentes por faixa temática</text>
<text x="40" y="74" fill="#b8a888" font-family="sans-serif" font-size="14">99 agentes (100–198) catalogados pela Central Suprema · ARA 199</text>
{barras}
<line x1="50" y1="300" x2="730" y2="300" stroke="#3d2f5e" stroke-width="2"/>
<text x="40" y="362" fill="#b8a888" font-family="sans-serif" font-size="13">Da lógica básica à carreira em tecnologia: fundamentos para a vida inteira.</text>
</svg>
"##
    )
}

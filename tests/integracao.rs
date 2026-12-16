use ara199::catalogo::CATALOGO;
use ara199::{buscar, contagem_por_faixa, demo_json, faixa_de, grafico_svg, normalizar};

#[test]
fn catalogo_completo_100_a_198() {
    assert_eq!(CATALOGO.len(), 99);
    for (i, a) in CATALOGO.iter().enumerate() {
        assert_eq!(a.numero, 100 + i as u16, "buraco no catálogo em {}", a.numero);
        assert!(!a.nome.is_empty() && !a.slogan.is_empty());
    }
    assert_eq!(CATALOGO[0].nome, "Lógica Básica");
    assert_eq!(CATALOGO[98].nome, "Carreira em Tecnologia");
}

#[test]
fn faixas_somam_99() {
    let total: usize = contagem_por_faixa().iter().map(|(_, q)| q).sum();
    assert_eq!(total, 99);
    assert_eq!(faixa_de(100), "Computação & Web");
    assert_eq!(faixa_de(198), "Mão na Massa & Futuro");
}

#[test]
fn busca_sem_acento_e_por_numero() {
    assert!(buscar("logica").iter().any(|a| a.numero == 100));
    assert!(buscar("SAUDE").len() >= 1);
    assert_eq!(buscar("137").len(), 1);
    assert_eq!(buscar("137")[0].nome, "Física do Cotidiano");
    assert_eq!(buscar("").len(), 99);
    assert!(buscar("xyzzy-inexistente").is_empty());
}

#[test]
fn normalizar_remove_acentos() {
    assert_eq!(normalizar("Lógica ÇÃÕ"), "logica cao");
}

#[test]
fn demo_e_grafico_deterministicos() {
    assert_eq!(demo_json(), demo_json());
    assert!(demo_json().contains("\"total\":99"));
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("faixa temática"));
}

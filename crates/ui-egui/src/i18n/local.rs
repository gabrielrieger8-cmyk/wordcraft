//! Translations kept in this repository for interface text the craft-i18n catalogs don't have
//! yet: the desktop style settings (File › Options › General). The catalogs come first; a string
//! they translate never reaches this table.

/// `s` in the language with BCP 47 code `code`, for the strings listed here.
pub(super) fn translate(code: &str, s: &str) -> Option<&'static str> {
    if !code.to_ascii_lowercase().starts_with("pt") {
        return None;
    }
    Some(match s {
        "macOS style interface" => "Interface no estilo do macOS",
        "A round close button in the title bar, rounded menus that highlight in blue, and the San Francisco interface fonts where they are installed." => {
            "Um botão de fechar redondo na barra de título, menus arredondados com destaque em azul e as fontes San Francisco na interface, onde estiverem instaladas."
        }
        "macOS style icons" => "Ícones no estilo do macOS",
        "Line icons in one colour instead of WordCraft's coloured icons. Needs the macOS style interface." => {
            "Ícones em traço de uma cor só, no lugar dos ícones coloridos do WordCraft. Precisa da interface no estilo do macOS."
        }
        "Translucent title area" => "Área de título translúcida",
        "The title bar and the tab strip let the desktop behind the window show through, blurred where the window system blurs behind windows." => {
            "A barra de título e a faixa das guias deixam aparecer a área de trabalho atrás da janela, desfocada onde o sistema de janelas desfoca o fundo."
        }
        "Title area opacity:" => "Opacidade da área de título:",
        "The translucent title area changes the next time WordCraft starts." => {
            "A área de título translúcida muda na próxima vez que o WordCraft for aberto."
        }
        "Mouse wheel speed:" => "Velocidade da roda do mouse:",
        "Mouse wheel acceleration:" => "Aceleração da roda do mouse:",
        "How far one step of the wheel scrolls, and how much further a fast turn goes. A touchpad keeps its own speed." => {
            "Quanto um passo da roda rola, e quanto mais longe vai um giro rápido. O touchpad mantém a própria velocidade."
        }
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::translate;

    #[test]
    fn only_portuguese_has_local_text_and_only_for_the_listed_strings() {
        assert_eq!(translate("pt-br", "Translucent title area"), Some("Área de título translúcida"));
        assert_eq!(translate("pt-PT", "Mouse wheel speed:"), Some("Velocidade da roda do mouse:"));
        assert_eq!(translate("pt-br", "Bold"), None);
        assert_eq!(translate("en", "Translucent title area"), None);
        assert_eq!(translate("", "Translucent title area"), None);
    }
}

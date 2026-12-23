//! Countries' names (`regions.ftl`), for those with a trusted list of
//! signing services (`manage::esign`).

/// The name, in the language shown, of the country a trusted list calls
/// `code`: ISO 3166-1's two letters, but EL for Greece and UK for the United
/// Kingdom. The code itself for another.
pub fn name(code: &str) -> String {
    match code {
        "AT" => t!("region-at").into(),
        "BE" => t!("region-be").into(),
        "BG" => t!("region-bg").into(),
        "CY" => t!("region-cy").into(),
        "CZ" => t!("region-cz").into(),
        "DE" => t!("region-de").into(),
        "DK" => t!("region-dk").into(),
        "EE" => t!("region-ee").into(),
        "EL" => t!("region-el").into(),
        "ES" => t!("region-es").into(),
        "FI" => t!("region-fi").into(),
        "FR" => t!("region-fr").into(),
        "HR" => t!("region-hr").into(),
        "HU" => t!("region-hu").into(),
        "IE" => t!("region-ie").into(),
        "IS" => t!("region-is").into(),
        "IT" => t!("region-it").into(),
        "LI" => t!("region-li").into(),
        "LT" => t!("region-lt").into(),
        "LU" => t!("region-lu").into(),
        "LV" => t!("region-lv").into(),
        "MT" => t!("region-mt").into(),
        "NL" => t!("region-nl").into(),
        "NO" => t!("region-no").into(),
        "PL" => t!("region-pl").into(),
        "PT" => t!("region-pt").into(),
        "RO" => t!("region-ro").into(),
        "SE" => t!("region-se").into(),
        "SI" => t!("region-si").into(),
        "SK" => t!("region-sk").into(),
        "UK" => t!("region-uk").into(),
        code => code.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn countries_are_named() {
        assert_eq!(super::name("EE"), "Estonia");
        assert_eq!(super::name("EL"), "Greece");
        assert_eq!(super::name("UK"), "United Kingdom");
        assert_eq!(super::name("XX"), "XX");
    }
}

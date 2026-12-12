pub fn ek_sil(kelime: &str) -> &str {
    kelime
        .split('\'')
        .next()
        .unwrap_or(kelime)
        .trim_end_matches('.')
        .trim_end_matches(',')
}

pub fn tirnak_temizle(kelime: &str) -> &str {
    kelime.trim_matches('"')
}

pub fn tip_cevir(ham_tip: &str) -> String {
    let temiz = ek_sil(ham_tip);

    if temiz.starts_with("Dizi<") && temiz.ends_with('>') {
        let ic_tip = &temiz[5..temiz.len() - 1];
        return format!("Vec<{}>", tip_cevir(ic_tip));
    }

    if temiz.starts_with("Secenek<") && temiz.ends_with('>') {
        let ic_tip = &temiz[8..temiz.len() - 1];
        return format!("Option<{}>", tip_cevir(ic_tip));
    }

    match temiz {
        "tamsayı" | "tamsayi" => "i32".to_string(),
        "buyuk_tamsayi" | "büyük_tamsayı" => "i64".to_string(),
        "imzasız" | "imzasiz" => "u32".to_string(),
        "boyut" => "usize".to_string(),
        "ondalık" | "ondalik" => "f64".to_string(),
        "mantıksal" | "mantiksal" => "bool".to_string(),
        "Metin" => "String".to_string(),
        "metin" => "&str".to_string(),
        "Yol" => "PathBuf".to_string(),
        "yol" => "&Path".to_string(),
        "bosluk" | "boşluk" => "()".to_string(),
        diger => diger.to_string(),
    }
}

pub fn deger_cevir(ham_deger: &str) -> String {
    match ham_deger.trim() {
        "doğru" | "dogru" => "true".to_string(),
        "yanlış" | "yanlis" => "false".to_string(),
        "Yok" => "None".to_string(),
        diger => diger.to_string(),
    }
}
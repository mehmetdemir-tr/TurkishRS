use crate::tipler::{deger_cevir, ek_sil, tip_cevir, tirnak_temizle};

pub fn derle_turkce_rust(kod: &str) -> String {
    let mut cikti = String::new();

    for satir in kod.lines() {
        let temiz = satir.trim();

        if temiz.is_empty() || temiz.starts_with("//") || temiz.starts_with('#') {
            cikti.push_str(satir);
            cikti.push('\n');
            continue;
        }

        let noktasiz = temiz.trim_end_matches('.');
        let cumle = noktasiz.trim_end_matches("basla").trim();

        if cumle.ends_with("kullan") {
            let kelimeler: Vec<&str> = cumle.split_whitespace().collect();
            let mut yol = Vec::new();
            for (i, &k) in kelimeler.iter().enumerate() {
                if (k == "kütüphanesinden" || k == "modülünden" || k == "modülünü" || k == "kullan") && i > 0 {
                    let parca = ek_sil(kelimeler[i - 1]);
                    if parca != "modülünü" && !yol.contains(&parca) {
                        yol.push(parca);
                    }
                }
            }
            cikti.push_str(&format!("use {};\n", yol.join("::")));
        }

        else if cumle == "sadece unix sistemlerde" || cumle == "sadece linux sistemlerde" {
            cikti.push_str("#[cfg(unix)]\n");
        } else if cumle == "sadece windows sistemlerde" {
            cikti.push_str("#[cfg(windows)]\n");
        }

        else if cumle.starts_with("yapı ") || cumle.starts_with("yapi ") {
            let kelimeler: Vec<&str> = cumle.split_whitespace().collect();
            let isim = kelimeler[1];
            cikti.push_str(&format!("struct {} {{\n", isim));
        }

        else if cumle.contains(" olarak ") && !cumle.ends_with("kullan") {
            let kelimeler: Vec<&str> = cumle.split_whitespace().collect();
            if kelimeler.len() >= 3 && kelimeler[1] == "olarak" {
                let rust_tipi = tip_cevir(kelimeler[0]);
                let alan_adi = kelimeler[2];
                cikti.push_str(&format!("    {}: {},\n", alan_adi, rust_tipi));
            }
        }

        else if cumle.contains("fonksiyonunu tanımla") {
            let kelimeler: Vec<&str> = cumle.split_whitespace().collect();
            let fonk_idx = kelimeler.iter().position(|&k| k == "fonksiyonunu").unwrap();
            let mut isim = kelimeler[fonk_idx - 1];
            if isim == "ana" || isim == "ana_fonksiyon" {
                isim = "main";
            }

            let mut donus_tipi = String::new();
            if let Some(donduren_idx) = kelimeler.iter().position(|&k| k == "döndüren") {
                let ham_tip = kelimeler[donduren_idx - 1];
                donus_tipi = format!(" -> {}", tip_cevir(ham_tip));
            }

            let mut parametreler = Vec::new();
            if let Some(param_idx) = kelimeler.iter().position(|&k| k == "parametreleriyle") {
                let param_bolumu = kelimeler[..param_idx].join(" ");
                for parca in param_bolumu.split(" ve ") {
                    let p_kelimeler: Vec<&str> = parca.trim().split_whitespace().collect();
                    if p_kelimeler.len() >= 2 {
                        parametreler.push(format!("{}: {}", p_kelimeler[0], tip_cevir(p_kelimeler[1])));
                    }
                }
            }

            cikti.push_str(&format!("fn {}({}){} {{\n", isim, parametreler.join(", "), donus_tipi));
        }

        else if cumle.starts_with("kullanıcıdan ") && cumle.ends_with("oku") {
            let kelimeler: Vec<&str> = cumle.split_whitespace().collect();
            let degisken = tirnak_temizle(kelimeler[1]);
            cikti.push_str(&format!(
                "    let mut {} = String::new();\n    std::io::stdin().read_line(&mut {}).expect(\"Okuma hatası\");\n    let {} = {}.trim();\n",
                degisken, degisken, degisken, degisken
            ));
        }

        else if cumle.ends_with("adında klasör oluştur") {
            let klasor = cumle.split_whitespace().next().unwrap();
            cikti.push_str(&format!("    std::fs::create_dir_all({}).expect(\"Klasör oluşturulamadı\");\n", klasor));
        } else if cumle.contains("dosyasına") && cumle.ends_with("yaz") {
            let kelimeler: Vec<&str> = cumle.split_whitespace().collect();
            let dosya = kelimeler[0];
            let icerik = kelimeler[2..kelimeler.len() - 1].join(" ");
            cikti.push_str(&format!("    std::fs::write({}, {}).expect(\"Dosyaya yazılamadı\");\n", dosya, icerik));
        } else if cumle.contains("dosyasını") && cumle.ends_with("oku") {
            let kelimeler: Vec<&str> = cumle.split_whitespace().collect();
            let dosya = kelimeler[0];
            let degisken = tirnak_temizle(kelimeler[2]);
            cikti.push_str(&format!("    let {} = std::fs::read_to_string({}).expect(\"Dosya okunamadı\");\n", degisken, dosya));
        }

        else if cumle.ends_with("dizi oluştur") {
            let isim = tirnak_temizle(cumle.split_whitespace().next().unwrap());
            cikti.push_str(&format!("    let mut {} = Vec::new();\n", isim));
        } else if cumle.contains("dizisine") && cumle.ends_with("ekle") {
            let kelimeler: Vec<&str> = cumle.split_whitespace().collect();
            let dizi_adi = tirnak_temizle(kelimeler[0]);
            let eleman = kelimeler[2..kelimeler.len() - 1].join(" ");
            cikti.push_str(&format!("    {}.push({});\n", dizi_adi, eleman));
        } else if cumle.contains("dizisindeki her") && cumle.ends_with("için dön") {
            let kelimeler: Vec<&str> = cumle.split_whitespace().collect();
            let dizi_adi = tirnak_temizle(kelimeler[0]);
            let eleman_adi = tirnak_temizle(kelimeler[3]);
            cikti.push_str(&format!("    for {} in &{} {{\n", eleman_adi, dizi_adi));
        }

        else if cumle.ends_with("değişken oluştur") {
            let kelimeler: Vec<&str> = cumle.split_whitespace().collect();
            let isim = tirnak_temizle(kelimeler[0]);
            let adinda_idx = kelimeler.iter().position(|&k| k == "adında").unwrap();
            let degerinde_idx = kelimeler.iter().position(|&k| k == "değerinde").unwrap();
            let ham_deger = kelimeler[adinda_idx + 1..degerinde_idx].join(" ");
            let deger = deger_cevir(&ham_deger);

            let mut_str = if cumle.contains("değiştirilebilir") { "mut " } else { "" };
            cikti.push_str(&format!("    let {}{} = {};\n", mut_str, isim, deger));
        } else if cumle.contains("değerini") && cumle.ends_with("yap") {
            let kelimeler: Vec<&str> = cumle.split_whitespace().collect();
            let isim = tirnak_temizle(kelimeler[0]);
            let ham_deger = kelimeler[2..kelimeler.len() - 1].join(" ");
            cikti.push_str(&format!("    {} = {};\n", isim, deger_cevir(&ham_deger)));
        } else if cumle.contains("değerini") && cumle.ends_with("artır") {
            let kelimeler: Vec<&str> = cumle.split_whitespace().collect();
            let isim = tirnak_temizle(kelimeler[0]);
            let miktar = kelimeler[2];
            cikti.push_str(&format!("    {} += {};\n", isim, miktar));
        }

        else if cumle.contains("kadar") && cumle.contains("ile dön") {
            let kelimeler: Vec<&str> = cumle.split_whitespace().collect();
            let baslangic = ek_sil(kelimeler[0]);
            let bitis = ek_sil(kelimeler[1]);
            let degisken = tirnak_temizle(kelimeler[3]);
            cikti.push_str(&format!("    for {} in {}..{} {{\n", degisken, baslangic, bitis));
        } else if cumle.contains("küçükken dön") {
            let kelimeler: Vec<&str> = cumle.split_whitespace().collect();
            let sol = tirnak_temizle(kelimeler[0]);
            let sag = ek_sil(kelimeler[1]);
            cikti.push_str(&format!("    while {} < {} {{\n", sol, sag));
        }

        else if cumle.starts_with("eğer ") || cumle.starts_with("değilse eğer ") {
            let on_ek = if cumle.starts_with("değilse") { "} else if" } else { "if" };
            let temiz_kosul = cumle
                .trim_start_matches("değilse ")
                .trim_start_matches("eğer ")
                .trim();

            let kelimeler: Vec<&str> = temiz_kosul.split_whitespace().collect();
            let sol = tirnak_temizle(kelimeler[0]);
            let sag = deger_cevir(ek_sil(kelimeler[1]));
            let op = match kelimeler[2] {
                "büyükse" => ">",
                "küçükse" => "<",
                "eşitse" => "==",
                "eşit" => "!=",
                _ => "==",
            };
            cikti.push_str(&format!("    {} {} {} {} {{\n", on_ek, sol, op, sag));
        } else if cumle == "bitir yoksa" || cumle == "yoksa" {
            cikti.push_str("    } else {\n");
        }

        else if cumle.ends_with("değerini döndür") {
            let deger = cumle.trim_end_matches("değerini döndür").trim();
            cikti.push_str(&format!("    return {};\n", deger_cevir(deger)));
        } else if cumle.ends_with("hata yazdır") {
            let icerik = cumle.trim_end_matches("hata yazdır").trim();
            cikti.push_str(&format!("    eprintln!({});\n", icerik));
        } else if cumle.ends_with("yazdır") {
            let icerik = cumle.trim_end_matches("yazdır").trim();
            cikti.push_str(&format!("    println!({});\n", icerik));
        }

        else if cumle == "bitir" {
            cikti.push_str("}\n");
        }

        else {
            cikti.push_str(satir);
            cikti.push('\n');
        }
    }

    cikti
}
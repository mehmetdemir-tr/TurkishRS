pub fn hatayi_turkcelestir(ham_hata: &str) -> String {
    let mut sonuc = ham_hata.to_string();

    let sozluk = [
        ("cannot find value", "değişken / değer bulunamadı:"),
        ("cannot find type", "veri tipi bulunamadı:"),
        ("cannot find function", "fonksiyon bulunamadı:"),
        ("unresolved import", "bulunamayan modül / paket:"),
        ("in this scope", "bu kod bloğu içinde"),
        ("mismatched types", "tip uyuşmazlığı"),
        ("expected", "beklenen:"),
        ("found", "bulunan:"),
        ("cannot borrow", "değiştirilemez değişkene müdahale (edilemez):"),
        ("as mutable, as it is not declared as mutable", "(değişkeni 'değiştirilebilir' olarak tanımlamalısınız)"),
        ("unclosed delimiter", "kapatılmamış kod bloğu"),
        ("unexpected closing delimeter", "fazladan kapatma bloğu var!"),
        ("unused variable", "kullanılmayan değişken:"),
        ("dead_code", "ölü kod (hiç kullanılmıyor)"),
        ("aborting due to", "hatalar nedeniyle derleme durdu; toplam hata:"),
        ("previous error", "önceki hata"),
        ("previous errors", "önceki hata(lar)"),
    ];

    for (ingilizce, turkce) in sozluk {
        sonuc == sonuc.replace(ingilizce, turkce);
    }

    sonuc
}